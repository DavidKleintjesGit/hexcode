use laravel::prelude::*;

use crate::board::infrastructure::board_sources::BoardSources;

use crate::desktop::actions::StartClaudeAction;
use crate::desktop::objects::{ClaudeStartInput, ClaudeStartObject};
use crate::desktop::repositories::DesktopRepository;

pub async fn store(
    board_sources: Inject<BoardSources>,
    desktop_repository: Inject<dyn DesktopRepository>,
    Valid(input): Valid<ClaudeStartInput>,
) -> laravel::Result<Redirect> {
    StartClaudeAction {
        claude_start_object: ClaudeStartObject::from(input),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object(), &*desktop_repository)
    .await?;

    Ok(Redirect::back())
}
