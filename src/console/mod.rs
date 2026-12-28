mod inspire;

use laravel::container::Inject;
use laravel::schedule::{self, Schedule};

use crate::usage::actions::TakeClaudeRateLimitAction;
use crate::usage::repositories::{ClaudeRateLimitRepository, TokenLogRepository, UsageMeasurementRepository};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .call(take_claude_rate_limit)
        .name("take-claude-rate-limit")
        .every_five_minutes();
}

/// Stores what Claude reports about the limits, so the history of a limit fills while no page is open.
async fn take_claude_rate_limit(
    claude_rate_limit_repository: Inject<dyn ClaudeRateLimitRepository>,
    usage_measurement_repository: Inject<dyn UsageMeasurementRepository>,
    token_log_repository: Inject<dyn TokenLogRepository>,
) -> laravel::Result<()> {
    TakeClaudeRateLimitAction {
        now: laravel::now().timestamp(),
    }
    .handle(
        &*claude_rate_limit_repository,
        &*usage_measurement_repository,
        &*token_log_repository,
    )
    .await?;
    Ok(())
}
