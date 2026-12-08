use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{board, dismissals, search, sessions, settings, spellbook, summons};

pub fn routes(route: &mut Router) {
    route.get("/", board::index);
    route.get("/oproepen/{key}", summons::create);
    route.get("/opruimen/{key}", dismissals::create);
    route.get("/sessies", sessions::index);
    route.get("/zoeken", search::index);
    route.get("/spreukenboek", spellbook::index);
    route.get("/instellingen", settings::edit);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
