use laravel::cache;
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::board::actions::{BuildBoardAction, ListSourcesAction};
use crate::board::entities::FetchView;
use crate::pull_request::repositories::PullRequestRepository;
use crate::session::repositories::SessionRepository;
use crate::ticket::repositories::TicketRepository;
use crate::worktree::repositories::WorktreeRepository;

/// How often the pages fetch every source again.
const FETCH_EVERY_SECONDS: u32 = 15;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let ticket_repository = laravel::resolve::<dyn TicketRepository>().await?;
        let pull_request_repository = laravel::resolve::<dyn PullRequestRepository>().await?;
        let worktree_repository = laravel::resolve::<dyn WorktreeRepository>().await?;
        let session_repository = laravel::resolve::<dyn SessionRepository>().await?;
        let now = laravel::now();

        let source_entities = ListSourcesAction.handle(
            &*ticket_repository,
            &*pull_request_repository,
            &*worktree_repository,
            &*session_repository,
        );
        // The count is kept for a little under one fetch round, so a page and its badge share one build.
        let waiting_on_you = cache::remember("board:waiting-on-you", 10.seconds(), async || {
            let board_entity = BuildBoardAction { now: now.timestamp() }
                .handle(
                    &*ticket_repository,
                    &*pull_request_repository,
                    &*worktree_repository,
                    &*session_repository,
                )
                .await?;
            Ok::<_, laravel::Error>(board_entity.waiting_on_me())
        })
        .await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            fetch => FetchView {
                updated: now.in_tz("Europe/Amsterdam")?.strftime("%H:%M").to_string(),
                every_seconds: FETCH_EVERY_SECONDS,
                sources: source_entities.to_view(),
            },
            waitingOnYou => waiting_on_you,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
