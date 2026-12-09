use laravel::prelude::*;

use crate::pull_request::actions::ListOpenCommentsAction;
use crate::pull_request::entities::PullRequestCommentView;
use crate::pull_request::objects::{OpenCommentsInput, PullRequestRefObject};
use crate::pull_request::repositories::PullRequestRepository;

pub async fn index(
    pull_request_repository: Inject<dyn PullRequestRepository>,
    Query(input): Query<OpenCommentsInput>,
) -> laravel::Result<Json<Vec<PullRequestCommentView>>> {
    let pull_request_comment_entities = ListOpenCommentsAction {
        pull_request_ref_object: PullRequestRefObject::from(input),
    }
    .handle(&*pull_request_repository)
    .await?;

    Ok(Json(pull_request_comment_entities.to_view()))
}
