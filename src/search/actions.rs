use laravel::time::Timestamp;

use crate::board::actions::BuildBoardAction;
use crate::pull_request::repositories::PullRequestRepository;
use crate::search::entities::SearchIndexEntity;
use crate::session::actions::ListSessionsAction;
use crate::session::repositories::SessionRepository;
use crate::spellbook::actions::ListSpellbookAction;
use crate::spellbook::repositories::SpellbookRepository;
use crate::ticket::repositories::TicketRepository;
use crate::worktree::repositories::WorktreeRepository;

/// Gathers the board, the sessions and the spellbook into one index to search in.
pub struct BuildSearchIndexAction {
    pub now: Timestamp,
}

/// The stores the search index is gathered from.
pub struct SearchSourcesObject<'a> {
    pub ticket_repository: &'a dyn TicketRepository,
    pub pull_request_repository: &'a dyn PullRequestRepository,
    pub worktree_repository: &'a dyn WorktreeRepository,
    pub session_repository: &'a dyn SessionRepository,
    pub spellbook_repository: &'a dyn SpellbookRepository,
}

impl BuildSearchIndexAction {
    /// # Errors
    ///
    /// Returns an error when the sessions or the spellbook cannot be read.
    pub async fn handle(self, sources: SearchSourcesObject<'_>) -> laravel::Result<SearchIndexEntity> {
        let (board_entity, session_entities, scope_entities) = tokio::join!(
            BuildBoardAction { now: self.now }.handle(
                sources.ticket_repository,
                sources.pull_request_repository,
                sources.worktree_repository,
                sources.session_repository,
            ),
            ListSessionsAction.handle(sources.session_repository),
            ListSpellbookAction.handle(sources.spellbook_repository),
        );
        Ok(SearchIndexEntity {
            board: board_entity?,
            sessions: session_entities?,
            scopes: scope_entities?,
        })
    }
}
