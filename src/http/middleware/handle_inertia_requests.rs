use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::archive::repositories::ArchiveRepository;
use crate::board::actions::{BoardSourcesObject, ListSourcesAction, ShowBoardPageAction};
use crate::board::entities::FetchView;
use crate::board::repositories::BoardSnapshotRepository;
use crate::database::repositories::DatabaseRepository;
use crate::pull_request::repositories::PullRequestRepository;
use crate::review::repositories::ReviewRoundRepository;
use crate::session::repositories::SessionRepository;
use crate::site::repositories::SiteRepository;
use crate::ticket::repositories::TicketRepository;
use crate::worktree::repositories::WorktreeRepository;

/// How often the pages fetch every source again.
const FETCH_EVERY_SECONDS: u32 = 15;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let snapshot_repository = laravel::resolve::<dyn BoardSnapshotRepository>().await?;
        let ticket_repository = laravel::resolve::<dyn TicketRepository>().await?;
        let pull_request_repository = laravel::resolve::<dyn PullRequestRepository>().await?;
        let worktree_repository = laravel::resolve::<dyn WorktreeRepository>().await?;
        let session_repository = laravel::resolve::<dyn SessionRepository>().await?;
        let archive_repository = laravel::resolve::<dyn ArchiveRepository>().await?;
        let site_repository = laravel::resolve::<dyn SiteRepository>().await?;
        let review_round_repository = laravel::resolve::<dyn ReviewRoundRepository>().await?;
        let database_repository = laravel::resolve::<dyn DatabaseRepository>().await?;
        let now = laravel::now();

        let source_entities = ListSourcesAction.handle(
            &*ticket_repository,
            &*pull_request_repository,
            &*worktree_repository,
            &*session_repository,
        );
        let (board_entity, card_archive_entities) = ShowBoardPageAction { now: now.timestamp() }
            .handle(
                BoardSourcesObject {
                    snapshot_repository: &*snapshot_repository,
                    ticket_repository: &*ticket_repository,
                    pull_request_repository: &*pull_request_repository,
                    worktree_repository: &*worktree_repository,
                    session_repository: &*session_repository,
                    site_repository: &*site_repository,
                    review_round_repository: &*review_round_repository,
                    database_repository: &*database_repository,
                },
                &*archive_repository,
            )
            .await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            fetch => FetchView {
                updated: now.in_tz("Europe/Amsterdam")?.strftime("%H:%M").to_string(),
                every_seconds: FETCH_EVERY_SECONDS,
                sources: source_entities.to_view(),
            },
            waitingOnYou => board_entity.waiting_on_me(&card_archive_entities),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
