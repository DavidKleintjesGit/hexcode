use std::collections::BTreeMap;

use async_trait::async_trait;
use laravel::container::singleton;
use laravel::storage;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::archive::entities::{ArchiveRecordEntity, ArchiveRecordEntityCollection};
use crate::archive::repositories::ArchiveRepository;
use crate::board::entities::CardKey;

/// The file on the default disk that holds the archive, one record per card key.
const ARCHIVE_FILE: &str = "archived-cards.json";

/// Keeps the archive in a JSON file on the app's own storage disk.
pub struct StorageArchiveRepository {
    writing: Mutex<()>,
}

#[singleton(as = dyn ArchiveRepository)]
async fn storage_archive_repository() -> laravel::Result<StorageArchiveRepository> {
    Ok(StorageArchiveRepository {
        writing: Mutex::new(()),
    })
}

#[derive(Clone, Serialize, Deserialize)]
struct ArchiveRecord {
    archived: bool,
    status: String,
}

type ArchiveFile = BTreeMap<String, ArchiveRecord>;

async fn read() -> laravel::Result<ArchiveFile> {
    if storage::missing(ARCHIVE_FILE).await? {
        return Ok(ArchiveFile::new());
    }
    storage::json(ARCHIVE_FILE).await
}

async fn write(archive_file: &ArchiveFile) -> laravel::Result<()> {
    storage::put(ARCHIVE_FILE, serde_json::to_vec_pretty(archive_file)?).await?;
    Ok(())
}

fn to_entity(key: &str, record: &ArchiveRecord) -> ArchiveRecordEntity {
    ArchiveRecordEntity {
        key: CardKey(key.to_owned()),
        archived: record.archived,
        status_at_archiving: record.status.clone(),
    }
}

#[async_trait]
impl ArchiveRepository for StorageArchiveRepository {
    async fn all(&self) -> laravel::Result<ArchiveRecordEntityCollection> {
        let archive_file = read().await?;
        Ok(ArchiveRecordEntityCollection(
            archive_file
                .iter()
                .map(|(key, record)| to_entity(key, record))
                .collect(),
        ))
    }

    async fn archive(&self, key: &CardKey, status: &str) -> laravel::Result<ArchiveRecordEntity> {
        let _writing = self.writing.lock().await;
        let mut archive_file = read().await?;
        let record = ArchiveRecord {
            archived: true,
            status: status.to_owned(),
        };
        archive_file.insert(key.0.clone(), record.clone());
        write(&archive_file).await?;
        Ok(to_entity(&key.0, &record))
    }

    async fn restore(&self, key: &CardKey) -> laravel::Result<ArchiveRecordEntity> {
        let _writing = self.writing.lock().await;
        let mut archive_file = read().await?;
        let record = archive_file
            .get_mut(&key.0)
            .ok_or_else(|| laravel::Error::msg(format!("no archive record for {}", key.0)))?;
        record.archived = false;
        let restored = record.clone();
        write(&archive_file).await?;
        Ok(to_entity(&key.0, &restored))
    }
}
