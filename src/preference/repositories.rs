use async_trait::async_trait;

use crate::preference::entities::BoardPreferenceEntity;
use crate::preference::objects::BoardPreferenceObject;

#[async_trait]
pub trait BoardPreferenceRepository: Send + Sync {
    /// How the board was last left; `None` before it was ever saved.
    ///
    /// # Errors
    ///
    /// Returns an error when the stored preference cannot be read.
    async fn find(&self) -> laravel::Result<Option<BoardPreferenceEntity>>;

    /// Stores how the board is left, in place of what was stored before.
    ///
    /// # Errors
    ///
    /// Returns an error when the preference cannot be written.
    async fn save(&self, board_preference_object: BoardPreferenceObject) -> laravel::Result<BoardPreferenceEntity>;
}
