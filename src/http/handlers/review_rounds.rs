use laravel::prelude::*;
use serde_json::json;

use crate::review::actions::RecordReviewRoundAction;
use crate::review::objects::{ReviewRoundInput, ReviewRoundObject};
use crate::review::repositories::ReviewRoundRepository;

pub async fn store(
    review_round_repository: Inject<dyn ReviewRoundRepository>,
    Valid(input): Valid<ReviewRoundInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    RecordReviewRoundAction {
        review_round_object: ReviewRoundObject::from(input),
        now: laravel::now().timestamp(),
    }
    .handle(&*review_round_repository)
    .await?;

    Ok(Json(json!({ "recorded": true })))
}
