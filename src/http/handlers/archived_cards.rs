use laravel::prelude::*;

use crate::board::infrastructure::board_sources::BoardSources;

use crate::archive::actions::ArchiveCardAction;
use crate::archive::objects::{CardArchiveInput, CardArchiveObject};
use crate::archive::repositories::ArchiveRepository;

pub async fn store(
    board_sources: Inject<BoardSources>,
    archive_repository: Inject<dyn ArchiveRepository>,
    Valid(input): Valid<CardArchiveInput>,
) -> laravel::Result<Redirect> {
    ArchiveCardAction {
        card_archive_object: CardArchiveObject::from(input),
        now: laravel::now().timestamp(),
    }
    .handle(board_sources.object(), &*archive_repository)
    .await?;

    Ok(Redirect::back())
}
