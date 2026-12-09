use async_trait::async_trait;

use crate::archive::entities::{ArchiveRecordEntity, ArchiveRecordEntityCollection};
use crate::board::entities::CardKey;

#[async_trait]
pub trait ArchiveRepository: Send + Sync {
    /// Every card that was ever archived, archived now or brought back.
    ///
    /// # Errors
    ///
    /// Returns an error when the archive cannot be read.
    async fn all(&self) -> laravel::Result<ArchiveRecordEntityCollection>;

    /// Archives a card, with the status it has now.
    ///
    /// # Errors
    ///
    /// Returns an error when the archive cannot be read or written.
    async fn archive(&self, key: &CardKey, status: &str) -> laravel::Result<ArchiveRecordEntity>;

    /// Brings an archived card back onto the board; its record stays, marked as not archived.
    ///
    /// # Errors
    ///
    /// Returns an error when the archive cannot be read or written, or holds no record for the card.
    async fn restore(&self, key: &CardKey) -> laravel::Result<ArchiveRecordEntity>;
}
