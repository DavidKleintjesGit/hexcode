use laravel::prelude::*;

use crate::board::infrastructure::board_sources::BoardSources;

use crate::board::entities::CardKey;
use crate::desktop::actions::OpenCardInGitClientAction;
use crate::desktop::repositories::DesktopRepository;

pub async fn store(
    Params(key): Params<String>,
    board_sources: Inject<BoardSources>,
    desktop_repository: Inject<dyn DesktopRepository>,
) -> laravel::Result<Redirect> {
    OpenCardInGitClientAction {
        key: CardKey(key),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object(), &*desktop_repository)
    .await?;

    Ok(Redirect::back())
}
