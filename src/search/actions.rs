use laravel::time::Timestamp;

use crate::board::actions::{BoardSourcesObject, ShowBoardAction};
use crate::search::entities::SearchIndexEntity;
use crate::session::actions::ListSessionsAction;
use crate::spellbook::actions::ListSpellbookAction;
use crate::spellbook::repositories::SpellbookRepository;

/// Gathers the board, the sessions and the spellbook into one index to search in.
pub struct BuildSearchIndexAction {
    pub now: Timestamp,
}

impl BuildSearchIndexAction {
    /// # Errors
    ///
    /// Returns an error when the board, the sessions or the spellbook cannot be read.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        spellbook_repository: &dyn SpellbookRepository,
    ) -> laravel::Result<SearchIndexEntity> {
        let (board_entity, session_entities, scope_entities) = tokio::join!(
            ShowBoardAction { now: self.now }.handle(board_sources),
            ListSessionsAction.handle(board_sources.session_repository),
            ListSpellbookAction.handle(spellbook_repository),
        );
        Ok(SearchIndexEntity {
            board: board_entity?,
            sessions: session_entities?,
            scopes: scope_entities?,
        })
    }
}
