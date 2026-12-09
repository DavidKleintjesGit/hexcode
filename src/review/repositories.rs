use async_trait::async_trait;
use laravel::time::Timestamp;

use crate::review::entities::{ReviewRoundEntity, ReviewRoundEntityCollection};
use crate::review::objects::ReviewRoundObject;

#[async_trait]
pub trait ReviewRoundRepository: Send + Sync {
    /// The last review round of every branch that had one.
    ///
    /// # Errors
    ///
    /// Returns an error when the record of review rounds cannot be read.
    async fn all(&self) -> laravel::Result<ReviewRoundEntityCollection>;

    /// Records a finished review round, in place of the branch's earlier one.
    ///
    /// # Errors
    ///
    /// Returns an error when the record of review rounds cannot be read or written.
    async fn record(
        &self,
        review_round_object: ReviewRoundObject,
        reviewed_at: Timestamp,
    ) -> laravel::Result<ReviewRoundEntity>;
}
