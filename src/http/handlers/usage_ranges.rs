use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::session::repositories::SessionRepository;
use crate::usage::actions::{EstimateWeekBudgetAction, ShowRangeSessionsAction};
use crate::usage::entities::{UsageMeasureEnum, UsageRangeView};
use crate::usage::repositories::{ClaudeRateLimitRepository, TokenLogRepository, UsageMeasurementRepository};

/// A stretch dragged out on the usage chart, as unix seconds.
#[laravel::query]
pub struct UsageRangeInput {
    van: i64,
    tot: i64,
    maat: Option<String>,
}

pub async fn index(
    claude_rate_limit_repository: Inject<dyn ClaudeRateLimitRepository>,
    usage_measurement_repository: Inject<dyn UsageMeasurementRepository>,
    token_log_repository: Inject<dyn TokenLogRepository>,
    session_repository: Inject<dyn SessionRepository>,
    Query(input): Query<UsageRangeInput>,
) -> laravel::Result<Json<UsageRangeView>> {
    let start = Timestamp::from_second(input.van).map_err(|_| laravel::abort(422))?;
    let end = Timestamp::from_second(input.tot).map_err(|_| laravel::abort(422))?;
    let measure = UsageMeasureEnum::from_key(input.maat.as_deref().unwrap_or_default());
    let week_budget = EstimateWeekBudgetAction {
        now: laravel::now().timestamp(),
    }
    .handle(
        &*claude_rate_limit_repository,
        &*usage_measurement_repository,
        &*token_log_repository,
    )
    .await?;
    let usage_range_entity = ShowRangeSessionsAction { start, end, measure }
        .handle(&*token_log_repository, &*session_repository)
        .await?;
    Ok(Json(usage_range_entity.to_view(week_budget)))
}
