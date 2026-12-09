use std::path::Path;

use laravel::time::Timestamp;

use crate::board::actions::{BoardSourcesObject, ShowBoardAction};
use crate::board::entities::CardKey;
use crate::desktop::objects::{ClaudeStartObject, LooseCopyCleanUpObject};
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

/// Opens the folder a card's work lies in in GitKraken.
pub struct OpenCardInGitClientAction {
    pub key: CardKey,
    pub now: Timestamp,
}

impl OpenCardInGitClientAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card or the card has no folder, and an error when the
    /// board cannot be built or GitKraken cannot be started.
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
        desktop_repository.open_in_git_client(Path::new(folder)).await
    }
}

/// Starts a new Claude Desktop session for a card's work, with its prompt filled in and unsent.
pub struct StartClaudeAction {
    pub claude_start_object: ClaudeStartObject,
    pub now: Timestamp,
}

impl StartClaudeAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card, and an error when the board cannot be built or the
    /// link cannot be handed to Windows.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let card_entity = board_entity
            .cards
            .iter()
            .find(|card_entity| card_entity.key == self.claude_start_object.key)
            .ok_or_else(|| laravel::abort(404))?;
        let launch_view = card_entity.launch_view(self.claude_start_object.task);
        desktop_repository.open_claude_link(&launch_view.url).await
    }
}

/// Starts a new Claude Desktop session that cleans up a loose working copy, with its prompt unsent.
pub struct StartLooseCopyCleanUpAction {
    pub loose_copy_clean_up_object: LooseCopyCleanUpObject,
    pub now: Timestamp,
}

impl StartLooseCopyCleanUpAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such loose copy, and an error when the board cannot be built or
    /// the link cannot be handed to Windows.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let loose_copy_entity = board_entity
            .loose_copies
            .iter()
            .find(|loose_copy_entity| {
                loose_copy_entity.project == self.loose_copy_clean_up_object.project
                    && loose_copy_entity.name == self.loose_copy_clean_up_object.name
            })
            .ok_or_else(|| laravel::abort(404))?;
        desktop_repository
            .open_claude_link(&loose_copy_entity.clean_up_view().url)
            .await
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
        desktop_repository.open_session(&session_entity.id).await
    }
}
