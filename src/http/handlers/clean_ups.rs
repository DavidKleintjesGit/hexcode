use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::board::infrastructure::board_sources::BoardSources;
use crate::desktop::clean_up_inventory::inventory;
use crate::desktop::repositories::DesktopRepository;

#[laravel::input]
#[validate(anyone)]
pub struct CleanUpSelection {
    #[validate(required)]
    rows: Vec<String>,
}

pub async fn index(sources: Inject<BoardSources>) -> laravel::Result<Page> {
    let rows = inventory(sources.object()).await?.into_rows();
    Ok(inertia::render("CleanUps/Index", props! { rows }))
}

pub async fn store(
    sources: Inject<BoardSources>,
    desktop: Inject<dyn DesktopRepository>,
    Valid(input): Valid<CleanUpSelection>,
) -> laravel::Result<Redirect> {
    let prompt = inventory(sources.object()).await?.prompt(&input.rows).ok_or_else(|| {
        InvalidInput::new().with("rows", "De inventaris is gewijzigd. Controleer je selectie opnieuw.")
    })?;
    desktop
        .open_claude_link(&format!("claude://code/new?q={}", urlencoding::encode(&prompt)))
        .await?;
    Ok(Redirect::back())
}
