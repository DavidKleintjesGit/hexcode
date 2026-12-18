use async_trait::async_trait;
use laravel::time::Timestamp;

use crate::usage::entities::{
    ClaudeRateLimitEntity, TokenRecordEntityCollection, UsageMeasurementEntity, UsageMeasurementEntityCollection,
};

/// One measurement: what Claude reported and what was counted in the logs at that moment.
pub struct UsageCountObject {
    pub taken_at: Timestamp,
    pub week_percent: f64,
    pub five_hour_percent: f64,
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
    async fn create(&self, usage_count_object: UsageCountObject) -> laravel::Result<UsageMeasurementEntity>;
}

#[async_trait]
pub trait ClaudeRateLimitRepository: Send + Sync {
    /// The limits Claude Code last reported to the status line, or `None` when it never did.
    ///
    /// # Errors
    ///
    /// Returns an error when the saved limits exist but cannot be read.
    async fn latest(&self) -> laravel::Result<Option<ClaudeRateLimitEntity>>;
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
