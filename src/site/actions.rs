use std::path::PathBuf;

use laravel::time::Timestamp;

use crate::board::actions::{BoardSourcesObject, ShowBoardAction};
use crate::site::entities::SiteEntity;
use crate::site::objects::SiteLinkObject;

/// Makes a Herd site for a card's working copy, named after the copy's folder and its project, such as
/// `feature-ql-146.qualitylane`.
pub struct LinkSiteAction {
    pub site_link_object: SiteLinkObject,
    pub now: Timestamp,
}

impl LinkSiteAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card or the card has no working copy, and an error when the
    /// board cannot be built or Herd fails.
    pub async fn handle(self, board_sources: BoardSourcesObject<'_>) -> laravel::Result<SiteEntity> {
        let site_repository = board_sources.site_repository;
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let card_entity = board_entity
            .cards
            .iter()
            .find(|card_entity| card_entity.key == self.site_link_object.key)
            .ok_or_else(|| laravel::abort(404))?;
        let copy_entity = card_entity.copy.as_ref().ok_or_else(|| laravel::abort(404))?;
        let folder = PathBuf::from(&copy_entity.folder);
        let folder_name = folder
            .file_name()
            .map(|name| name.to_string_lossy().to_lowercase())
            .ok_or_else(|| laravel::abort(404))?;
        site_repository
            .link(&folder, &format!("{folder_name}.{}", card_entity.project))
            .await
    }
}
