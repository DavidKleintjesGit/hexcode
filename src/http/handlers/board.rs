use laravel::inertia::{self, Page, props};

use crate::concept;

pub async fn index() -> Page {
    inertia::render("Board/Index", props! { columns => concept::board() })
}
