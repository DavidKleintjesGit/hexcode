use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::session::repositories::SessionRepository;
use crate::usage::actions::ShowRangeSessionsAction;
use crate::usage::entities::UsageRangeView;
use crate::usage::repositories::TokenLogRepository;

/// A stretch dragged out on the usage chart, as unix seconds.
#[laravel::query]
pub struct UsageRangeInput {
    van: i64,
    tot: i64,
}

pub async fn index(
    token_log_repository: Inject<dyn TokenLogRepository>,
    session_repository: Inject<dyn SessionRepository>,
    Query(input): Query<UsageRangeInput>,
) -> laravel::Result<Json<UsageRangeView>> {
    let start = Timestamp::from_second(input.van).map_err(|_| laravel::abort(422))?;
    let end = Timestamp::from_second(input.tot).map_err(|_| laravel::abort(422))?;
    let usage_range_entity = ShowRangeSessionsAction { start, end }
        .handle(&*token_log_repository, &*session_repository)
        .await?;
    Ok(Json(usage_range_entity.to_view()))
}
