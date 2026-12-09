use laravel::prelude::*;

use crate::board::infrastructure::board_sources::BoardSources;

use crate::desktop::actions::StartLooseCopyCleanUpAction;
use crate::desktop::objects::{LooseCopyCleanUpInput, LooseCopyCleanUpObject};
use crate::desktop::repositories::DesktopRepository;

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
