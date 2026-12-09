use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::board::entities::CardKey;
use crate::board::infrastructure::board_sources::BoardSources;
use crate::desktop::actions::{ShowSummonPageAction, StartSummonAction};
use crate::desktop::objects::{SummonInput, SummonObject};
use crate::desktop::repositories::DesktopRepository;

pub async fn create(board_sources: Inject<BoardSources>, Params(key): Params<String>) -> laravel::Result<Page> {
    let summon_page_view = ShowSummonPageAction {
        key: CardKey(key),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object())
    .await?;

    Ok(inertia::render("Summons/Create", props! { summon => summon_page_view }))
}

pub async fn store(
    board_sources: Inject<BoardSources>,
    desktop_repository: Inject<dyn DesktopRepository>,
    Valid(input): Valid<SummonInput>,
) -> laravel::Result<Redirect> {
    StartSummonAction {
        summon_object: SummonObject::from(input),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object(), &*desktop_repository)
    .await?;

    Ok(Redirect::back())
}
