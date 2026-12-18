use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::personal_work::PersonalWorkStore;
use crate::usage::actions::ShowUsageAction;
use crate::usage::repositories::{ClaudeRateLimitRepository, TokenLogRepository, UsageMeasurementRepository};
use crate::worktree::repositories::WorktreeRepository;

pub async fn index(
    claude_rate_limit_repository: Inject<dyn ClaudeRateLimitRepository>,
    usage_measurement_repository: Inject<dyn UsageMeasurementRepository>,
    token_log_repository: Inject<dyn TokenLogRepository>,
    worktree_repository: Inject<dyn WorktreeRepository>,
    personal_work: Inject<PersonalWorkStore>,
) -> laravel::Result<Page> {
    let (project_entities, personal_work) = tokio::try_join!(worktree_repository.projects(), personal_work.read())?;
    let usage_overview_entity = ShowUsageAction {
        now: laravel::now().timestamp(),
    }
    .handle(
        &*claude_rate_limit_repository,
        &*usage_measurement_repository,
        &*token_log_repository,
        &project_entities,
        &personal_work,
    )
    .await?;
    Ok(inertia::render(
        "Usage/Index",
        props! { usage => usage_overview_entity.to_view() },
    ))
}
