use std::collections::BTreeMap;

use async_trait::async_trait;
use laravel::container::singleton;
use laravel::storage;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::review::entities::{ReviewRoundEntity, ReviewRoundEntityCollection};
use crate::review::objects::ReviewRoundObject;
use crate::review::repositories::ReviewRoundRepository;
use crate::worktree::entities::{CommitHash, RepositorySlug};

/// The file on the default disk that holds the last review round per branch.
const REVIEW_ROUNDS_FILE: &str = "review-rounds.json";

/// Keeps the review rounds in a JSON file on the app's own storage disk.
pub struct StorageReviewRoundRepository {
    writing: Mutex<()>,
}

#[singleton(as = dyn ReviewRoundRepository)]
async fn storage_review_round_repository() -> laravel::Result<StorageReviewRoundRepository> {
    Ok(StorageReviewRoundRepository {
        writing: Mutex::new(()),
    })
}

#[derive(Clone, Serialize, Deserialize)]
struct ReviewRoundRecord {
    workspace: String,
    repository: String,
    branch: String,
    commit: String,
    findings: u32,
    reviewed_at: i64,
}

type ReviewRoundsFile = BTreeMap<String, ReviewRoundRecord>;

async fn read() -> laravel::Result<ReviewRoundsFile> {
    if storage::missing(REVIEW_ROUNDS_FILE).await? {
        return Ok(ReviewRoundsFile::new());
    }
    storage::json(REVIEW_ROUNDS_FILE).await
}

fn to_entity(record: &ReviewRoundRecord) -> laravel::Result<ReviewRoundEntity> {
    Ok(ReviewRoundEntity {
        repository: RepositorySlug {
            workspace: record.workspace.clone(),
            slug: record.repository.clone(),
        },
        branch: record.branch.clone(),
        commit: CommitHash(record.commit.clone()),
        findings: record.findings,
        reviewed_at: Timestamp::from_second(record.reviewed_at)?,
    })
}

#[async_trait]
impl ReviewRoundRepository for StorageReviewRoundRepository {
    async fn all(&self) -> laravel::Result<ReviewRoundEntityCollection> {
        let review_rounds_file = read().await?;
        Ok(ReviewRoundEntityCollection(
            review_rounds_file
                .values()
                .map(to_entity)
                .collect::<laravel::Result<_>>()?,
        ))
    }

    async fn record(
        &self,
        review_round_object: ReviewRoundObject,
        reviewed_at: Timestamp,
    ) -> laravel::Result<ReviewRoundEntity> {
        let _writing = self.writing.lock().await;
        let mut review_rounds_file = read().await?;
        let record = ReviewRoundRecord {
            workspace: review_round_object.repository.workspace,
            repository: review_round_object.repository.slug,
            branch: review_round_object.branch,
            commit: review_round_object.commit.0,
            findings: review_round_object.findings,
            reviewed_at: reviewed_at.as_second(),
        };
        review_rounds_file.insert(
            format!("{}/{}:{}", record.workspace, record.repository, record.branch),
            record.clone(),
        );
        storage::put(REVIEW_ROUNDS_FILE, serde_json::to_vec_pretty(&review_rounds_file)?).await?;
        to_entity(&record)
    }
}
