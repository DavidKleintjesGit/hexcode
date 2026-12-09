use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::archive::repositories::ArchiveRepository;
use crate::board::actions::{BoardSourcesObject, ShowBoardPageAction};
use crate::board::repositories::BoardSnapshotRepository;
use crate::pull_request::repositories::PullRequestRepository;
use crate::session::repositories::SessionRepository;
use crate::ticket::repositories::TicketRepository;
use crate::worktree::repositories::WorktreeRepository;

pub async fn index(
    snapshot_repository: Inject<dyn BoardSnapshotRepository>,
    ticket_repository: Inject<dyn TicketRepository>,
    pull_request_repository: Inject<dyn PullRequestRepository>,
    worktree_repository: Inject<dyn WorktreeRepository>,
    session_repository: Inject<dyn SessionRepository>,
    archive_repository: Inject<dyn ArchiveRepository>,
) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let (board_entity, card_archive_entities) = ShowBoardPageAction { now }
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

    Ok(inertia::render(
        "Board/Index",
        props! {
            columns => board_entity.to_view(now, &card_archive_entities),
            looseCopies => board_entity.loose_copies_view(),
        },
    ))
}
