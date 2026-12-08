use std::sync::Arc;

use laravel::time::Timestamp;

use crate::board::entities::BoardEntity;

/// Keeps the board as it was last built, so the page, its badge and the search spell share one build.
pub trait BoardSnapshotRepository: Send + Sync {
    /// The last board built at or after a moment; `None` when there is none that recent.
    fn latest_since(&self, moment: Timestamp) -> Option<Arc<BoardEntity>>;

    /// Keeps a board built at a moment as the latest.
    fn keep(&self, board_entity: Arc<BoardEntity>, built_at: Timestamp);
}
