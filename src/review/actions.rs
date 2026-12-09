use laravel::time::Timestamp;

use crate::review::entities::ReviewRoundEntity;
use crate::review::objects::ReviewRoundObject;
use crate::review::repositories::ReviewRoundRepository;

/// Records that a branch had a review round, at this moment.
pub struct RecordReviewRoundAction {
    pub review_round_object: ReviewRoundObject,
    pub now: Timestamp,
}

impl RecordReviewRoundAction {
    /// # Errors
    ///
    /// Returns an error when the record of review rounds cannot be read or written.
    pub async fn handle(
        self,
        review_round_repository: &dyn ReviewRoundRepository,
    ) -> laravel::Result<ReviewRoundEntity> {
        review_round_repository.record(self.review_round_object, self.now).await
    }
}
