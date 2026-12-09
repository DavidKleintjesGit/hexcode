use async_trait::async_trait;
use laravel::container::singleton;
use laravel::storage;
use serde::{Deserialize, Serialize};

use crate::preference::entities::{BoardPreferenceEntity, BoardSortKeyEnum};
use crate::preference::objects::BoardPreferenceObject;
use crate::preference::repositories::BoardPreferenceRepository;

/// The file on the default disk that holds how the board was last left.
const BOARD_PREFERENCE_FILE: &str = "board-preference.json";

/// Keeps the board preference in a JSON file on the app's own storage disk.
pub struct StorageBoardPreferenceRepository;

#[singleton(as = dyn BoardPreferenceRepository)]
async fn storage_board_preference_repository() -> laravel::Result<StorageBoardPreferenceRepository> {
    Ok(StorageBoardPreferenceRepository)
}

#[derive(Serialize, Deserialize)]
struct BoardPreferenceRecord {
    project: String,
    sort: Vec<BoardSortKeyEnum>,
    only_mine: bool,
    show_archived: bool,
    column: String,
}

fn to_entity(record: BoardPreferenceRecord) -> BoardPreferenceEntity {
    BoardPreferenceEntity {
        project: record.project,
        sort: record.sort,
        only_mine: record.only_mine,
        show_archived: record.show_archived,
        column: record.column,
    }
}

#[async_trait]
impl BoardPreferenceRepository for StorageBoardPreferenceRepository {
    async fn find(&self) -> laravel::Result<Option<BoardPreferenceEntity>> {
        if storage::missing(BOARD_PREFERENCE_FILE).await? {
            return Ok(None);
        }
        let record: BoardPreferenceRecord = storage::json(BOARD_PREFERENCE_FILE).await?;
        Ok(Some(to_entity(record)))
    }

    async fn save(&self, board_preference_object: BoardPreferenceObject) -> laravel::Result<BoardPreferenceEntity> {
        let record = BoardPreferenceRecord {
            project: board_preference_object.project,
            sort: board_preference_object.sort,
            only_mine: board_preference_object.only_mine,
            show_archived: board_preference_object.show_archived,
            column: board_preference_object.column,
        };
        storage::put(BOARD_PREFERENCE_FILE, serde_json::to_vec_pretty(&record)?).await?;
        Ok(to_entity(record))
    }
}
