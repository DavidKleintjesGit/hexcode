use laravel::prelude::*;

use crate::preference::actions::SaveBoardPreferenceAction;
use crate::preference::entities::BoardPreferenceView;
use crate::preference::objects::{BoardPreferenceInput, BoardPreferenceObject};
use crate::preference::repositories::BoardPreferenceRepository;

pub async fn store(
    board_preference_repository: Inject<dyn BoardPreferenceRepository>,
    Valid(input): Valid<BoardPreferenceInput>,
) -> laravel::Result<Json<BoardPreferenceView>> {
    let board_preference_entity = SaveBoardPreferenceAction {
        board_preference_object: BoardPreferenceObject::from(input),
    }
    .handle(&*board_preference_repository)
    .await?;

    Ok(Json(board_preference_entity.to_view()))
}
