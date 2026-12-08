use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::concept;

pub async fn create(Params(key): Params<String>) -> Page {
    inertia::render("Dismissals/Create", props! { dismissal => concept::dismissal(key) })
}
