use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::board::actions::BuildBoardAction;
use crate::pull_request::repositories::PullRequestRepository;
use crate::session::repositories::SessionRepository;
use crate::ticket::repositories::TicketRepository;
use crate::worktree::repositories::WorktreeRepository;

pub async fn index(
    ticket_repository: Inject<dyn TicketRepository>,
    pull_request_repository: Inject<dyn PullRequestRepository>,
    worktree_repository: Inject<dyn WorktreeRepository>,
    session_repository: Inject<dyn SessionRepository>,
) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let board_entity = BuildBoardAction { now }
        .handle(
            &*ticket_repository,
            &*pull_request_repository,
            &*worktree_repository,
            &*session_repository,
        )
        .await?;

    Ok(inertia::render(
        "Board/Index",
        props! {
            columns => board_entity.to_view(now),
            looseCopies => board_entity.loose_copies_view(),
        },
    ))
}
