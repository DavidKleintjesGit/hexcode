use laravel::prelude::*;
use serde_json::json;

use crate::pull_request::actions::ResolveCommentAction;
use crate::pull_request::objects::{CommentResolveInput, CommentResolveObject};
use crate::pull_request::repositories::PullRequestRepository;

pub async fn store(
    pull_request_repository: Inject<dyn PullRequestRepository>,
    Valid(input): Valid<CommentResolveInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    ResolveCommentAction {
        comment_resolve_object: CommentResolveObject::from(input),
    }
    .handle(&*pull_request_repository)
    .await?;

    Ok(Json(json!({ "resolved": true })))
}
