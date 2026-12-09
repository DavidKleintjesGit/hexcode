use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::board::infrastructure::board_sources::BoardSources;

use crate::archive::repositories::ArchiveRepository;
use crate::board::actions::ShowBoardPageAction;

pub async fn index(
    board_sources: Inject<BoardSources>,
    archive_repository: Inject<dyn ArchiveRepository>,
) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let (board_entity, card_archive_entities) = ShowBoardPageAction { now }
        .handle(board_sources.object(), &*archive_repository)
        .await?;

    Ok(inertia::render(
        "Board/Index",
        props! {
            columns => board_entity.to_view(now, &card_archive_entities),
            looseCopies => board_entity.loose_copies_view(),
        },
    ))
}
