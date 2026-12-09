use laravel::prelude::*;

use crate::board::actions::{BoardSourcesObject, RefreshBoardAction};
use crate::board::repositories::BoardSnapshotRepository;
use crate::pull_request::repositories::PullRequestRepository;
use crate::session::repositories::SessionRepository;
use crate::ticket::repositories::TicketRepository;
use crate::worktree::repositories::WorktreeRepository;

/// Builds the board in the background, so a page shows the latest build at once.
///
/// # Errors
///
/// Returns an error when the board cannot be built.
pub async fn refresh_board(
    snapshot_repository: Inject<dyn BoardSnapshotRepository>,
    ticket_repository: Inject<dyn TicketRepository>,
    pull_request_repository: Inject<dyn PullRequestRepository>,
    worktree_repository: Inject<dyn WorktreeRepository>,
    session_repository: Inject<dyn SessionRepository>,
) -> laravel::Result<()> {
    RefreshBoardAction {
        now: laravel::now().timestamp(),
    }
    .handle(BoardSourcesObject {
        snapshot_repository: &*snapshot_repository,
        ticket_repository: &*ticket_repository,
        pull_request_repository: &*pull_request_repository,
        worktree_repository: &*worktree_repository,
        session_repository: &*session_repository,
    })
    .await?;
    Ok(())
}
