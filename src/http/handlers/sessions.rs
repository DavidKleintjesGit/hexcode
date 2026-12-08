use laravel::inertia::{self, Page, props};

use crate::concept;

pub async fn index() -> Page {
    inertia::render("Sessions/Index", props! { sessions => concept::sessions() })
}
