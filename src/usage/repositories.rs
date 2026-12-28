use async_trait::async_trait;
use laravel::time::Timestamp;

use crate::session::entities::SessionTokenKindsEntity;

use crate::usage::entities::{
    ClaudeRateLimitEntity, ClaudeSignInEntity, SessionOpeningEntityCollection, TokenRecordEntityCollection,
    UsageMeasurementEntity, UsageMeasurementEntityCollection, UsageShareEntity, UsageWeekEntity,
    UsageWeekEntityCollection,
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
    pub week_weight: u64,
    pub five_hour_weight: u64,
    pub step: f64,
    /// The tokens of the week up to the measurement, per model and kind, to test any weighing against later.
    pub week_models: Vec<UsageModelTokensObject>,
    /// The tokens of the five-hour window up to the measurement, per model and kind.
    pub five_hour_models: Vec<UsageModelTokensObject>,
}

/// The tokens one model gave in a window, by kind.
pub struct UsageModelTokensObject {
    pub model: String,
    pub kinds: SessionTokenKindsEntity,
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

    /// Claude Code's sign-in on this computer, or `None` when it has none.
    ///
    /// # Errors
    ///
    /// Returns an error when the credentials file exists but cannot be read.
    async fn sign_in(&self) -> laravel::Result<Option<ClaudeSignInEntity>>;
}

#[async_trait]
pub trait TokenLogRepository: Send + Sync {
    /// Whether the logs have been read once since Hexcode started; starts that first read in the background when
    /// it has not begun.
    async fn ready(&self) -> bool;

    /// Every answer Claude Code logged on this computer from `since` on, with the tokens it took.
    ///
    /// # Errors
    ///
    /// Returns an error when the log folder exists but cannot be read.
    async fn since(&self, since: Timestamp) -> laravel::Result<TokenRecordEntityCollection>;

    /// How every session that started from `since` on began.
    ///
    /// # Errors
    ///
    /// Returns an error when the log folder exists but cannot be read.
    async fn openings_since(&self, since: Timestamp) -> laravel::Result<SessionOpeningEntityCollection>;
}

/// The summary of one finished week, from reset to reset.
pub struct UsageWeekObject {
    pub start: Timestamp,
    pub end: Timestamp,
    pub tokens: u64,
    /// The share of the limit Claude last reported for this week; `None` when it was not measured.
    pub final_percent: Option<f64>,
    pub projects: Vec<UsageShareEntity>,
    pub tickets: Vec<UsageShareEntity>,
    pub models: Vec<UsageShareEntity>,
    pub busiest_start: Option<Timestamp>,
    pub busiest_tokens: u64,
    pub busiest_projects: Vec<UsageShareEntity>,
    /// The tokens used since the start, counted up every hour until the end.
    pub timeline: Vec<(Timestamp, u64)>,
}

#[async_trait]
pub trait UsageWeekRepository: Send + Sync {
    /// Every stored week, newest first.
    ///
    /// # Errors
    ///
    /// Returns an error when the stored weeks cannot be read.
    async fn all(&self) -> laravel::Result<UsageWeekEntityCollection>;

    /// Stores the summary of a finished week.
    ///
    /// # Errors
    ///
    /// Returns an error when the weeks cannot be read or written.
    async fn create(&self, usage_week_object: UsageWeekObject) -> laravel::Result<UsageWeekEntity>;
}
