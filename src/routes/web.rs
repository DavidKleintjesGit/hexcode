use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    board, dismissals, folder_openings, search, session_openings, sessions, settings, spellbook, summons,
};

pub fn routes(route: &mut Router) {
    route.get("/", board::index);
    route.get("/oproepen/{key}", summons::create);
    route.get("/opruimen/{key}", dismissals::create);
    route.get("/sessies", sessions::index);
    route.post("/geopende-mappen/{key}", folder_openings::store);
    route.post("/geopende-sessies/{id}", session_openings::store);
    route.get("/zoeken", search::index);
    route.get("/spreukenboek", spellbook::index);
    route.get("/instellingen", settings::edit);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
