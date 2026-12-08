use laravel::prelude::*;

use crate::board::actions::BoardSourcesObject;
use crate::board::repositories::BoardSnapshotRepository;
use crate::pull_request::repositories::PullRequestRepository;
use crate::search::actions::BuildSearchIndexAction;
use crate::search::entities::SearchIndexView;
use crate::session::repositories::SessionRepository;
use crate::spellbook::repositories::SpellbookRepository;
use crate::ticket::repositories::TicketRepository;
use crate::worktree::repositories::WorktreeRepository;

pub async fn index(
    snapshot_repository: Inject<dyn BoardSnapshotRepository>,
    ticket_repository: Inject<dyn TicketRepository>,
    pull_request_repository: Inject<dyn PullRequestRepository>,
    worktree_repository: Inject<dyn WorktreeRepository>,
    session_repository: Inject<dyn SessionRepository>,
    spellbook_repository: Inject<dyn SpellbookRepository>,
) -> laravel::Result<Json<SearchIndexView>> {
    let now = laravel::now().timestamp();
    let search_index_entity = BuildSearchIndexAction { now }
        .handle(
            BoardSourcesObject {
                snapshot_repository: &*snapshot_repository,
                ticket_repository: &*ticket_repository,
                pull_request_repository: &*pull_request_repository,
                worktree_repository: &*worktree_repository,
                session_repository: &*session_repository,
            },
            &*spellbook_repository,
        )
        .await?;

    Ok(Json(search_index_entity.to_view(now)))
}
