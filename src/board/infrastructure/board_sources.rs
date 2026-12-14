use laravel::container::Inject;

use laravel::container::singleton;

use crate::board::actions::BoardSourcesObject;
use crate::board::repositories::BoardSnapshotRepository;
use crate::database::repositories::DatabaseRepository;
use crate::pull_request::repositories::PullRequestRepository;
use crate::review::repositories::ReviewRoundRepository;
use crate::session::repositories::SessionRepository;
use crate::site::repositories::SiteRepository;
use crate::ticket::repositories::TicketRepository;
use crate::worktree::repositories::WorktreeRepository;

/// Every store the board is built from, resolved once, so a handler takes them as one service.
pub struct BoardSources {
    snapshot_repository: Inject<dyn BoardSnapshotRepository>,
    ticket_repository: Inject<dyn TicketRepository>,
    pull_request_repository: Inject<dyn PullRequestRepository>,
    worktree_repository: Inject<dyn WorktreeRepository>,
    session_repository: Inject<dyn SessionRepository>,
    site_repository: Inject<dyn SiteRepository>,
    review_round_repository: Inject<dyn ReviewRoundRepository>,
    database_repository: Inject<dyn DatabaseRepository>,
}

#[singleton]
async fn board_sources() -> laravel::Result<BoardSources> {
    Ok(BoardSources {
        snapshot_repository: laravel::resolve::<dyn BoardSnapshotRepository>().await?,
        ticket_repository: laravel::resolve::<dyn TicketRepository>().await?,
        pull_request_repository: laravel::resolve::<dyn PullRequestRepository>().await?,
        worktree_repository: laravel::resolve::<dyn WorktreeRepository>().await?,
        session_repository: laravel::resolve::<dyn SessionRepository>().await?,
        site_repository: laravel::resolve::<dyn SiteRepository>().await?,
        review_round_repository: laravel::resolve::<dyn ReviewRoundRepository>().await?,
        database_repository: laravel::resolve::<dyn DatabaseRepository>().await?,
    })
}

impl BoardSources {
    pub fn object(&self) -> BoardSourcesObject<'_> {
        BoardSourcesObject {
            snapshot_repository: &*self.snapshot_repository,
            ticket_repository: &*self.ticket_repository,
            pull_request_repository: &*self.pull_request_repository,
            worktree_repository: &*self.worktree_repository,
            session_repository: &*self.session_repository,
            site_repository: &*self.site_repository,
            review_round_repository: &*self.review_round_repository,
            database_repository: &*self.database_repository,
        }
    }
}
