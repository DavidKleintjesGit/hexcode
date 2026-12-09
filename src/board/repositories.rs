use std::sync::Arc;

use crate::board::entities::BoardEntity;

/// Keeps the board as it was last built, so the page, its badge and the search spell share one build.
pub trait BoardSnapshotRepository: Send + Sync {
    /// The last board built; `None` before the first build.
    fn latest(&self) -> Option<Arc<BoardEntity>>;

    /// Keeps a board as the latest.
    fn keep(&self, board_entity: Arc<BoardEntity>);
}
