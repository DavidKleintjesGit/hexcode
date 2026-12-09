use laravel::prelude::*;

use crate::board::actions::BoardSourcesObject;
use crate::board::repositories::BoardSnapshotRepository;
use crate::desktop::actions::StartLooseCopyCleanUpAction;
use crate::desktop::objects::{LooseCopyCleanUpInput, LooseCopyCleanUpObject};
use crate::desktop::repositories::DesktopRepository;
use crate::pull_request::repositories::PullRequestRepository;
use crate::session::repositories::SessionRepository;
use crate::ticket::repositories::TicketRepository;
use crate::worktree::repositories::WorktreeRepository;

pub async fn store(
    snapshot_repository: Inject<dyn BoardSnapshotRepository>,
    ticket_repository: Inject<dyn TicketRepository>,
    pull_request_repository: Inject<dyn PullRequestRepository>,
    worktree_repository: Inject<dyn WorktreeRepository>,
    session_repository: Inject<dyn SessionRepository>,
    desktop_repository: Inject<dyn DesktopRepository>,
    Valid(input): Valid<LooseCopyCleanUpInput>,
) -> laravel::Result<Redirect> {
    StartLooseCopyCleanUpAction {
        loose_copy_clean_up_object: LooseCopyCleanUpObject::from(input),
        now: laravel::now().timestamp(),
    }
    .handle(
        BoardSourcesObject {
            snapshot_repository: &*snapshot_repository,
            ticket_repository: &*ticket_repository,
            pull_request_repository: &*pull_request_repository,
            worktree_repository: &*worktree_repository,
            session_repository: &*session_repository,
        },
        &*desktop_repository,
    )
    .await?;

    Ok(Redirect::back())
}
