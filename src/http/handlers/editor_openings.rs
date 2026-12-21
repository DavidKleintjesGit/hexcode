use laravel::prelude::*;

use crate::board::entities::CardKey;
use crate::board::infrastructure::board_sources::BoardSources;
use crate::desktop::actions::OpenCardInEditorAction;
use crate::desktop::repositories::DesktopRepository;

pub async fn store(
    Params(key): Params<String>,
    board_sources: Inject<BoardSources>,
    desktop_repository: Inject<dyn DesktopRepository>,
) -> laravel::Result<Redirect> {
    OpenCardInEditorAction {
        key: CardKey(key),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object(), &*desktop_repository)
    .await?;

    Ok(Redirect::back())
}
