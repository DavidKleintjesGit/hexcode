use laravel::prelude::*;

use crate::personal_work::PersonalWorkStore;
use crate::usage::actions::ShowUsageAction;
use crate::usage::entities::{UsageMeasureEnum, UsageSummaryView};
use crate::usage::repositories::{
    ClaudeRateLimitRepository, TokenLogRepository, UsageMeasurementRepository, UsageWeekRepository,
};
use crate::worktree::repositories::WorktreeRepository;

pub async fn index(
    claude_rate_limit_repository: Inject<dyn ClaudeRateLimitRepository>,
    usage_measurement_repository: Inject<dyn UsageMeasurementRepository>,
    usage_week_repository: Inject<dyn UsageWeekRepository>,
    token_log_repository: Inject<dyn TokenLogRepository>,
    worktree_repository: Inject<dyn WorktreeRepository>,
    personal_work: Inject<PersonalWorkStore>,
) -> laravel::Result<Json<UsageSummaryView>> {
    let (project_entities, personal_work) = tokio::try_join!(worktree_repository.projects(), personal_work.read())?;
    let Some(usage_overview_entity) = ShowUsageAction {
        now: laravel::now().timestamp(),
        weeks_back: 0,
        measure: UsageMeasureEnum::Count,
    }
    .handle(
        &*claude_rate_limit_repository,
        &*usage_measurement_repository,
        &*usage_week_repository,
        &*token_log_repository,
        &project_entities,
        &personal_work,
    )
    .await?
    else {
        return Err(laravel::abort(503));
    };
    Ok(Json(usage_overview_entity.to_summary_view()))
}
