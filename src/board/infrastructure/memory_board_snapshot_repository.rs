use std::sync::{Arc, Mutex};

use laravel::container::singleton;
use laravel::time::Timestamp;

use crate::board::entities::BoardEntity;
use crate::board::repositories::BoardSnapshotRepository;

/// Holds the latest board in the memory of the running app.
pub struct MemoryBoardSnapshotRepository {
    latest: Mutex<Option<(Timestamp, Arc<BoardEntity>)>>,
}

#[singleton(as = dyn BoardSnapshotRepository)]
async fn memory_board_snapshot_repository() -> laravel::Result<MemoryBoardSnapshotRepository> {
    Ok(MemoryBoardSnapshotRepository {
        latest: Mutex::new(None),
    })
}

impl BoardSnapshotRepository for MemoryBoardSnapshotRepository {
    fn latest_since(&self, moment: Timestamp) -> Option<Arc<BoardEntity>> {
        let latest = self.latest.lock().ok()?;
        latest
            .as_ref()
            .filter(|(built_at, _)| *built_at >= moment)
            .map(|(_, board_entity)| Arc::clone(board_entity))
    }

    fn keep(&self, board_entity: Arc<BoardEntity>, built_at: Timestamp) {
        if let Ok(mut latest) = self.latest.lock() {
            *latest = Some((built_at, board_entity));
        }
    }
}
