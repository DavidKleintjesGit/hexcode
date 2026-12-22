use async_trait::async_trait;
use laravel::container::singleton;
use laravel::storage;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::usage::entities::{UsageMeasurementEntity, UsageMeasurementEntityCollection};
use crate::usage::repositories::{UsageCountObject, UsageMeasurementRepository};

/// The file on the default disk that holds every measurement.
const USAGE_MEASUREMENT_FILE: &str = "usage-measurements.json";

/// Keeps the usage measurements in a JSON file on the app's own storage disk.
pub struct StorageUsageMeasurementRepository {
    writing: Mutex<()>,
}

#[singleton(as = dyn UsageMeasurementRepository)]
async fn storage_usage_measurement_repository() -> laravel::Result<StorageUsageMeasurementRepository> {
    Ok(StorageUsageMeasurementRepository {
        writing: Mutex::new(()),
    })
}

#[derive(Clone, Serialize, Deserialize)]
struct UsageMeasurementRecord {
    taken_at: Timestamp,
    week_percent: f64,
    week_resets_at: Timestamp,
    week_tokens: u64,
    five_hour_percent: f64,
    five_hour_resets_at: Timestamp,
    five_hour_tokens: u64,
    #[serde(default)]
    week_weight: Option<u64>,
    #[serde(default)]
    five_hour_weight: Option<u64>,
    #[serde(default = "whole_percent")]
    step: f64,
}

fn whole_percent() -> f64 {
    1.0
}

fn to_entity(record: UsageMeasurementRecord) -> UsageMeasurementEntity {
    UsageMeasurementEntity {
        taken_at: record.taken_at,
        week_percent: record.week_percent,
        week_resets_at: record.week_resets_at,
        week_tokens: record.week_tokens,
        five_hour_percent: record.five_hour_percent,
        five_hour_resets_at: record.five_hour_resets_at,
        five_hour_tokens: record.five_hour_tokens,
        week_weight: record.week_weight,
        five_hour_weight: record.five_hour_weight,
        step: record.step,
    }
}

async fn records() -> laravel::Result<Vec<UsageMeasurementRecord>> {
    if storage::missing(USAGE_MEASUREMENT_FILE).await? {
        return Ok(Vec::new());
    }
    storage::json(USAGE_MEASUREMENT_FILE).await
}

#[async_trait]
impl UsageMeasurementRepository for StorageUsageMeasurementRepository {
    async fn all(&self) -> laravel::Result<UsageMeasurementEntityCollection> {
        Ok(UsageMeasurementEntityCollection(
            records().await?.into_iter().map(to_entity).collect(),
        ))
    }

    async fn create(&self, usage_count_object: UsageCountObject) -> laravel::Result<UsageMeasurementEntity> {
        let _writing = self.writing.lock().await;
        let mut records = records().await?;
        // A measurement is known by its moment: two requests that took the same report store it once.
        if let Some(known) = records
            .iter()
            .find(|record| record.taken_at == usage_count_object.taken_at)
        {
            return Ok(to_entity(known.clone()));
        }
        let record = UsageMeasurementRecord {
            taken_at: usage_count_object.taken_at,
            week_percent: usage_count_object.week_percent,
            week_resets_at: usage_count_object.week_resets_at,
            week_tokens: usage_count_object.week_tokens,
            five_hour_percent: usage_count_object.five_hour_percent,
            five_hour_resets_at: usage_count_object.five_hour_resets_at,
            five_hour_tokens: usage_count_object.five_hour_tokens,
            week_weight: Some(usage_count_object.week_weight),
            five_hour_weight: Some(usage_count_object.five_hour_weight),
            step: usage_count_object.step,
        };
        records.push(record.clone());
        storage::put(USAGE_MEASUREMENT_FILE, serde_json::to_vec_pretty(&records)?).await?;
        Ok(to_entity(record))
    }
}
