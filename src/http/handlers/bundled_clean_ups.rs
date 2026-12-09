use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::board::infrastructure::board_sources::BoardSources;
use crate::desktop::actions::{ShowBundledCleanUpPageAction, StartBundledCleanUpAction};
use crate::desktop::objects::{
    BundledCleanUpInput, BundledCleanUpObject, BundledCleanUpPageInput, BundledCleanUpPageObject,
};
use crate::desktop::repositories::DesktopRepository;

pub async fn create(
    board_sources: Inject<BoardSources>,
    Query(input): Query<BundledCleanUpPageInput>,
) -> laravel::Result<Page> {
    let clean_up_page_views = ShowBundledCleanUpPageAction {
        bundled_clean_up_page_object: BundledCleanUpPageObject::from(input),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object())
    .await?;

    Ok(inertia::render(
        "BundledCleanUps/Create",
        props! { dismissals => clean_up_page_views },
    ))
}

pub async fn store(
    board_sources: Inject<BoardSources>,
    desktop_repository: Inject<dyn DesktopRepository>,
    Valid(input): Valid<BundledCleanUpInput>,
) -> laravel::Result<Redirect> {
    StartBundledCleanUpAction {
        bundled_clean_up_object: BundledCleanUpObject::from(input),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object(), &*desktop_repository)
    .await?;

    Ok(Redirect::back())
}
