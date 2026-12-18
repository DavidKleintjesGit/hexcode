use async_trait::async_trait;
use laravel::time::Timestamp;

use crate::usage::entities::{TokenRecordEntityCollection, UsageMeasurementEntity, UsageMeasurementEntityCollection};
use crate::usage::objects::UsageMeasurementObject;

/// What was counted when a measurement was taken, beside what the user read off Claude.
pub struct UsageCountObject {
    pub taken_at: Timestamp,
    pub week_resets_at: Timestamp,
    pub five_hour_resets_at: Timestamp,
    pub week_tokens: u64,
    pub five_hour_tokens: u64,
}

#[async_trait]
pub trait UsageMeasurementRepository: Send + Sync {
    /// Every measurement, oldest first.
    ///
    /// # Errors
    ///
    /// Returns an error when the stored measurements cannot be read.
    async fn all(&self) -> laravel::Result<UsageMeasurementEntityCollection>;

    /// Stores a measurement after the earlier ones.
    ///
    /// # Errors
    ///
    /// Returns an error when the measurements cannot be read or written.
    async fn create(
        &self,
        usage_measurement_object: UsageMeasurementObject,
        usage_count_object: UsageCountObject,
    ) -> laravel::Result<UsageMeasurementEntity>;
}

#[async_trait]
pub trait TokenLogRepository: Send + Sync {
    /// Every answer Claude Code logged on this computer from `since` on, with the tokens it took.
    ///
    /// # Errors
    ///
    /// Returns an error when the log folder exists but cannot be read.
    async fn since(&self, since: Timestamp) -> laravel::Result<TokenRecordEntityCollection>;
}
