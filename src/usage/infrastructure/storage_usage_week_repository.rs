use async_trait::async_trait;
use laravel::container::singleton;
use laravel::storage;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::usage::entities::{UsageShareEntity, UsageWeekEntity, UsageWeekEntityCollection};
use crate::usage::repositories::{UsageWeekObject, UsageWeekRepository};

/// The file on the default disk that holds every week summary.
const USAGE_WEEK_FILE: &str = "usage-weeks.json";

/// Keeps the week summaries in a JSON file on the app's own storage disk.
pub struct StorageUsageWeekRepository {
    writing: Mutex<()>,
}

#[singleton(as = dyn UsageWeekRepository)]
async fn storage_usage_week_repository() -> laravel::Result<StorageUsageWeekRepository> {
    Ok(StorageUsageWeekRepository {
        writing: Mutex::new(()),
    })
}

#[derive(Clone, Serialize, Deserialize)]
struct UsageWeekRecord {
    start: Timestamp,
    end: Timestamp,
    tokens: u64,
    final_percent: Option<f64>,
    projects: Vec<(String, u64)>,
    tickets: Vec<(String, u64)>,
    models: Vec<(String, u64)>,
    busiest_start: Option<Timestamp>,
    busiest_tokens: u64,
    busiest_projects: Vec<(String, u64)>,
    timeline: Vec<(Timestamp, u64)>,
}

fn to_shares(pairs: Vec<(String, u64)>) -> Vec<UsageShareEntity> {
    pairs
        .into_iter()
        .map(|(name, tokens)| UsageShareEntity { name, tokens, cost: 0 })
        .collect()
}

fn to_pairs(shares: Vec<UsageShareEntity>) -> Vec<(String, u64)> {
    shares.into_iter().map(|share| (share.name, share.tokens)).collect()
}

fn to_entity(record: UsageWeekRecord) -> UsageWeekEntity {
    UsageWeekEntity {
        start: record.start,
        end: record.end,
        tokens: record.tokens,
        final_percent: record.final_percent,
        projects: to_shares(record.projects),
        tickets: to_shares(record.tickets),
        models: to_shares(record.models),
        busiest_start: record.busiest_start,
        busiest_tokens: record.busiest_tokens,
        busiest_projects: to_shares(record.busiest_projects),
        timeline: record.timeline,
        kinds: Vec::new(),
    }
}

async fn records() -> laravel::Result<Vec<UsageWeekRecord>> {
    if storage::missing(USAGE_WEEK_FILE).await? {
        return Ok(Vec::new());
    }
    storage::json(USAGE_WEEK_FILE).await
}

#[async_trait]
impl UsageWeekRepository for StorageUsageWeekRepository {
    async fn all(&self) -> laravel::Result<UsageWeekEntityCollection> {
        let mut weeks: Vec<UsageWeekEntity> = records().await?.into_iter().map(to_entity).collect();
        weeks.sort_by_key(|week| std::cmp::Reverse(week.end));
        // A week is one summary; a copy stored twice is read once.
        weeks.dedup_by_key(|week| week.start);
        Ok(UsageWeekEntityCollection(weeks))
    }

    async fn create(&self, usage_week_object: UsageWeekObject) -> laravel::Result<UsageWeekEntity> {
        let _writing = self.writing.lock().await;
        let mut records = records().await?;
        // Pages that open together can each find the week missing; the first one stored is kept.
        if let Some(stored) = records.iter().find(|record| record.start == usage_week_object.start) {
            return Ok(to_entity(stored.clone()));
        }
        let record = UsageWeekRecord {
            start: usage_week_object.start,
            end: usage_week_object.end,
            tokens: usage_week_object.tokens,
            final_percent: usage_week_object.final_percent,
            projects: to_pairs(usage_week_object.projects),
            tickets: to_pairs(usage_week_object.tickets),
            models: to_pairs(usage_week_object.models),
            busiest_start: usage_week_object.busiest_start,
            busiest_tokens: usage_week_object.busiest_tokens,
            busiest_projects: to_pairs(usage_week_object.busiest_projects),
            timeline: usage_week_object.timeline,
        };
        records.push(record.clone());
        storage::put(USAGE_WEEK_FILE, serde_json::to_vec(&records)?).await?;
        Ok(to_entity(record))
    }
}
