use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::board::infrastructure::board_sources::BoardSources;

use crate::desktop::actions::{ShowLooseCopyCleanUpPageAction, StartLooseCopyCleanUpAction};
use crate::desktop::objects::{LooseCopyCleanUpInput, LooseCopyCleanUpObject, LooseCopyInput, LooseCopyObject};
use crate::desktop::repositories::DesktopRepository;

pub async fn create(board_sources: Inject<BoardSources>, Query(input): Query<LooseCopyInput>) -> laravel::Result<Page> {
    let clean_up_page_view = ShowLooseCopyCleanUpPageAction {
        loose_copy_object: LooseCopyObject::from(input),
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
    Valid(input): Valid<LooseCopyCleanUpInput>,
) -> laravel::Result<Redirect> {
    StartLooseCopyCleanUpAction {
        loose_copy_clean_up_object: LooseCopyCleanUpObject::from(input),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object(), &*desktop_repository)
    .await?;

    Ok(Redirect::back())
}
