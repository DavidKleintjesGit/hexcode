use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::spellbook::actions::ListSpellbookAction;
use crate::spellbook::repositories::SpellbookRepository;

pub async fn index(spellbook_repository: Inject<dyn SpellbookRepository>) -> laravel::Result<Page> {
    let scope_entities = ListSpellbookAction.handle(&*spellbook_repository).await?;

    Ok(inertia::render(
        "Spellbook/Index",
        props! { scopes => scope_entities.to_view() },
    ))
}
