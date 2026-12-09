use laravel::prelude::*;

use crate::archive::actions::ArchiveCardAction;
use crate::archive::objects::{CardArchiveInput, CardArchiveObject};
use crate::archive::repositories::ArchiveRepository;
use crate::board::actions::BoardSourcesObject;
use crate::board::repositories::BoardSnapshotRepository;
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
    archive_repository: Inject<dyn ArchiveRepository>,
    Valid(input): Valid<CardArchiveInput>,
) -> laravel::Result<Redirect> {
    ArchiveCardAction {
        card_archive_object: CardArchiveObject::from(input),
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
        &*archive_repository,
    )
    .await?;

    Ok(Redirect::back())
}
