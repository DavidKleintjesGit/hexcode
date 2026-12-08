use laravel::inertia::{self, Page, props};

use crate::concept;

pub async fn index() -> Page {
    inertia::render("Spellbook/Index", props! { scopes => concept::spellbook() })
}
