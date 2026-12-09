use std::sync::{Arc, Mutex};

use laravel::container::singleton;

use crate::board::entities::BoardEntity;
use crate::board::repositories::BoardSnapshotRepository;

/// Holds the latest board in the memory of the running app.
pub struct MemoryBoardSnapshotRepository {
    latest: Mutex<Option<Arc<BoardEntity>>>,
}

#[singleton(as = dyn BoardSnapshotRepository)]
async fn memory_board_snapshot_repository() -> laravel::Result<MemoryBoardSnapshotRepository> {
    Ok(MemoryBoardSnapshotRepository {
        latest: Mutex::new(None),
    })
}

impl BoardSnapshotRepository for MemoryBoardSnapshotRepository {
    fn latest(&self) -> Option<Arc<BoardEntity>> {
        self.latest.lock().ok()?.as_ref().map(Arc::clone)
    }

    fn keep(&self, board_entity: Arc<BoardEntity>) {
        if let Ok(mut latest) = self.latest.lock() {
            *latest = Some(board_entity);
        }
    }
}
