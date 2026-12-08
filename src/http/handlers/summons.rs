use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::concept;

pub async fn create(Params(key): Params<String>) -> Page {
    inertia::render("Summons/Create", props! { summon => concept::summon(key) })
}
