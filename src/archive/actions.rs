use laravel::time::Timestamp;

use crate::archive::entities::ArchiveRecordEntity;
use crate::archive::objects::CardArchiveObject;
use crate::archive::repositories::ArchiveRepository;
use crate::board::actions::{BoardSourcesObject, ShowBoardAction};

/// Archives a card with the status it has on the board now.
pub struct ArchiveCardAction {
    pub card_archive_object: CardArchiveObject,
    pub now: Timestamp,
}

impl ArchiveCardAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card, and an error when the board cannot be built or the
    /// archive cannot be written.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        archive_repository: &dyn ArchiveRepository,
    ) -> laravel::Result<ArchiveRecordEntity> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let card_entity = board_entity
            .cards
            .iter()
            .find(|card_entity| card_entity.key == self.card_archive_object.key)
            .ok_or_else(|| laravel::abort(404))?;
        archive_repository
            .archive(&card_entity.key, &card_entity.state.status.label())
            .await
    }
}

/// Brings an archived card back onto the board.
pub struct RestoreCardAction {
    pub card_archive_object: CardArchiveObject,
}

impl RestoreCardAction {
    /// # Errors
    ///
    /// Returns an error when the archive holds no record for the card or cannot be written.
    pub async fn handle(self, archive_repository: &dyn ArchiveRepository) -> laravel::Result<ArchiveRecordEntity> {
        archive_repository.restore(&self.card_archive_object.key).await
    }
}
