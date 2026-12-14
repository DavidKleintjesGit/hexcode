use laravel::prelude::*;

use crate::board::infrastructure::board_sources::BoardSources;
use crate::desktop::actions::StartLooseDatabaseCleanUpAction;
use crate::desktop::objects::{LooseDatabaseCleanUpInput, LooseDatabaseCleanUpObject};
use crate::desktop::repositories::DesktopRepository;

pub async fn store(
    board_sources: Inject<BoardSources>,
    desktop_repository: Inject<dyn DesktopRepository>,
    Valid(input): Valid<LooseDatabaseCleanUpInput>,
) -> laravel::Result<Redirect> {
    StartLooseDatabaseCleanUpAction {
        loose_database_clean_up_object: LooseDatabaseCleanUpObject::from(input),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object(), &*desktop_repository)
    .await?;

    Ok(Redirect::back())
}
