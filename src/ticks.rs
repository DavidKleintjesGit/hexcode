use laravel::prelude::*;

use crate::board::infrastructure::board_sources::BoardSources;

use crate::board::actions::RefreshBoardAction;

/// Builds the board in the background, so a page shows the latest build at once.
///
/// # Errors
///
/// Returns an error when the board cannot be built.
pub async fn refresh_board(board_sources: Inject<BoardSources>) -> laravel::Result<()> {
    RefreshBoardAction {
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object())
    .await?;
    Ok(())
}
