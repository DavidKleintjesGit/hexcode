use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::board::entities::CardKey;
use crate::board::infrastructure::board_sources::BoardSources;
use crate::desktop::actions::{ShowCleanUpPageAction, StartCleanUpAction};
use crate::desktop::objects::{CleanUpInput, CleanUpObject};
use crate::desktop::repositories::DesktopRepository;

pub async fn create(board_sources: Inject<BoardSources>, Params(key): Params<String>) -> laravel::Result<Page> {
    let clean_up_page_view = ShowCleanUpPageAction {
        key: CardKey(key),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object())
    .await?;

    Ok(inertia::render(
        "Dismissals/Create",
        props! { dismissal => clean_up_page_view },
    ))
}

pub async fn store(
    board_sources: Inject<BoardSources>,
    desktop_repository: Inject<dyn DesktopRepository>,
    Valid(input): Valid<CleanUpInput>,
) -> laravel::Result<Redirect> {
    StartCleanUpAction {
        clean_up_object: CleanUpObject::from(input),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object(), &*desktop_repository)
    .await?;

    Ok(Redirect::back())
}
