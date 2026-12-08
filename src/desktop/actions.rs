use std::path::Path;

use laravel::time::Timestamp;

use crate::board::actions::{BoardSourcesObject, ShowBoardAction};
use crate::board::entities::CardKey;
use crate::desktop::repositories::DesktopRepository;
use crate::session::entities::SessionId;
use crate::session::repositories::SessionRepository;

/// Opens the folder a card's work lies in.
pub struct OpenCardFolderAction {
    pub key: CardKey,
    pub now: Timestamp,
}

impl OpenCardFolderAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card or the card has no folder, and an error when the
    /// board cannot be built or Explorer cannot be started.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let folder = board_entity
            .cards
            .iter()
            .find(|card_entity| card_entity.key == self.key)
            .and_then(|card_entity| card_entity.folder())
            .ok_or_else(|| laravel::abort(404))?;
        desktop_repository.open_folder(Path::new(folder)).await
    }
}

/// Opens a Code session in Claude Desktop.
pub struct OpenSessionAction {
    pub session_id: SessionId,
}

impl OpenSessionAction {
    /// # Errors
    ///
    /// Returns a 404 when no open session has this id or Claude Desktop recorded no CLI session for it,
    /// and an error when the sessions cannot be read or the Claude CLI fails.
    pub async fn handle(
        self,
        session_repository: &dyn SessionRepository,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let session_entities = session_repository.all_open().await?;
        let session_entity = session_entities
            .0
            .iter()
            .find(|session_entity| session_entity.id == self.session_id)
            .ok_or_else(|| laravel::abort(404))?;
        let cli_session_id = session_entity
            .cli_session_id
            .as_ref()
            .ok_or_else(|| laravel::abort(404))?;
        desktop_repository
            .open_session(cli_session_id, &session_entity.folder)
            .await
    }
}
