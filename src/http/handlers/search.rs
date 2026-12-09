use laravel::prelude::*;

use crate::board::infrastructure::board_sources::BoardSources;

use crate::search::actions::BuildSearchIndexAction;
use crate::search::entities::SearchIndexView;
use crate::spellbook::repositories::SpellbookRepository;

pub async fn index(
    board_sources: Inject<BoardSources>,
    spellbook_repository: Inject<dyn SpellbookRepository>,
) -> laravel::Result<Json<SearchIndexView>> {
    let now = laravel::now().timestamp();
    let search_index_entity = BuildSearchIndexAction { now }
        .handle(board_sources.object(), &*spellbook_repository)
        .await?;

    Ok(Json(search_index_entity.to_view(now)))
}
