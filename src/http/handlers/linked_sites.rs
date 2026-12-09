use laravel::prelude::*;

use crate::board::infrastructure::board_sources::BoardSources;

use crate::site::actions::LinkSiteAction;
use crate::site::entities::SiteView;
use crate::site::objects::{SiteLinkInput, SiteLinkObject};

pub async fn store(
    board_sources: Inject<BoardSources>,
    Valid(input): Valid<SiteLinkInput>,
) -> laravel::Result<Json<SiteView>> {
    let site_entity = LinkSiteAction {
        site_link_object: SiteLinkObject::from(input),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object())
    .await?;

    Ok(Json(site_entity.to_view()))
}
