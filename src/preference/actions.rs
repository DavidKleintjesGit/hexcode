use crate::preference::entities::BoardPreferenceEntity;
use crate::preference::objects::BoardPreferenceObject;
use crate::preference::repositories::BoardPreferenceRepository;

/// Remembers how the user left the board.
pub struct SaveBoardPreferenceAction {
    pub board_preference_object: BoardPreferenceObject,
}

impl SaveBoardPreferenceAction {
    /// # Errors
    ///
    /// Returns an error when the preference cannot be written.
    pub async fn handle(
        self,
        board_preference_repository: &dyn BoardPreferenceRepository,
    ) -> laravel::Result<BoardPreferenceEntity> {
        board_preference_repository.save(self.board_preference_object).await
    }
}

/// Reads how the user last left the board.
pub struct ShowBoardPreferenceAction;

impl ShowBoardPreferenceAction {
    /// # Errors
    ///
    /// Returns an error when the stored preference cannot be read.
    pub async fn handle(
        self,
        board_preference_repository: &dyn BoardPreferenceRepository,
    ) -> laravel::Result<Option<BoardPreferenceEntity>> {
        board_preference_repository.find().await
    }
}
