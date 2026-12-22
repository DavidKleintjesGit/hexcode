use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::board::actions::ShowBoardAction;
use crate::board::infrastructure::board_sources::BoardSources;
use crate::personal_work::{PersonalWorkStore, apply_projects};
use crate::session::actions::{ListSessionsAction, ShowSessionUsageAction};
use crate::session::entities::{SessionId, SessionPeriodEnum};
use crate::session::repositories::{SessionLogRepository, SessionRepository};
use crate::session::usage::ClaudeUsage;
use crate::usage::actions::EstimateWeekBudgetAction;
use crate::usage::entities::UsageMeasureEnum;
use crate::usage::repositories::{ClaudeRateLimitRepository, TokenLogRepository, UsageMeasurementRepository};

pub async fn index(
    session_repository: Inject<dyn SessionRepository>,
    board_sources: Inject<BoardSources>,
    personal_work: Inject<PersonalWorkStore>,
    claude_usage: Inject<ClaudeUsage>,
) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let (mut sessions, board, work) = tokio::try_join!(
        ListSessionsAction.handle(&*session_repository),
        ShowBoardAction { now }.handle(board_sources.object()),
        personal_work.read(),
    )?;
    apply_projects(&work, &mut sessions);
    let session_views = sessions.to_view(now);
    let session_tasks: std::collections::BTreeMap<_, _> = sessions
        .0
        .iter()
        .filter_map(|session| work.task_for(session).map(|task| (session.id.0.clone(), task)))
        .collect();
    let mut task_choices: std::collections::BTreeMap<_, _> = work
        .tasks
        .iter()
        .map(|task| (task.code.clone(), task.title.clone()))
        .collect();
    task_choices.extend(board.cards.iter().map(|card| (card.key.0.clone(), card.title.clone())));

    Ok(inertia::render(
        "Sessions/Index",
        props! {
            sessions => session_views,
            usage => inertia::defer(async move || claude_usage.for_sessions(&sessions).await),
            sessionTasks => session_tasks,
            taskChoices => task_choices,
        },
    ))
}

/// The stretch of a session to show: a period by name, or a stretch dragged out as unix seconds.
#[laravel::query]
pub struct SessionRangeInput {
    periode: Option<String>,
    van: Option<i64>,
    tot: Option<i64>,
    maat: Option<String>,
}

#[allow(
    clippy::too_many_arguments,
    reason = "every argument is a store the framework injects"
)]
pub async fn show(
    Params(id): Params<String>,
    Query(input): Query<SessionRangeInput>,
    session_repository: Inject<dyn SessionRepository>,
    session_log_repository: Inject<dyn SessionLogRepository>,
    claude_usage: Inject<ClaudeUsage>,
    personal_work: Inject<PersonalWorkStore>,
    claude_rate_limit_repository: Inject<dyn ClaudeRateLimitRepository>,
    usage_measurement_repository: Inject<dyn UsageMeasurementRepository>,
    token_log_repository: Inject<dyn TokenLogRepository>,
) -> laravel::Result<Page> {
    let work = personal_work.read().await?;
    let now = laravel::now().timestamp();
    let measure = UsageMeasureEnum::from_key(input.maat.as_deref().unwrap_or_default());
    let week_budget = match measure {
        UsageMeasureEnum::Weight => {
            EstimateWeekBudgetAction { now }
                .handle(
                    &*claude_rate_limit_repository,
                    &*usage_measurement_repository,
                    &*token_log_repository,
                )
                .await?
        }
        UsageMeasureEnum::Count => None,
    };
    let session_usage_entity = ShowSessionUsageAction {
        session_id: SessionId(id),
        period: SessionPeriodEnum::from_key(input.periode.as_deref().unwrap_or_default()),
        chosen: input.van.zip(input.tot).and_then(|(van, tot)| {
            laravel::time::Timestamp::from_second(van)
                .ok()
                .zip(laravel::time::Timestamp::from_second(tot).ok())
        }),
        now,
        measure,
        week_budget,
    }
    .handle(&*session_repository, &*session_log_repository, &claude_usage, &work)
    .await?;
    Ok(inertia::render(
        "Sessions/Show",
        props! { usage => session_usage_entity.to_view(now) },
    ))
}
