use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    archived_cards, board, bundled_clean_ups, claude_starts, dismissals, folder_openings, git_client_openings,
    loose_copy_clean_ups, loose_database_clean_ups, restored_cards, search, session_openings, sessions, settings,
    spellbook, summons,
};

pub fn routes(route: &mut Router) {
    route.get("/", board::index);
    route.get("/oproepen/{key}", summons::create);
    route.post("/oproepen", summons::store);
    route.get("/opruimen/{key}", dismissals::create);
    route.post("/opruimen", dismissals::store);
    route.get("/gebundelde-opruimingen/create", bundled_clean_ups::create);
    route.post("/gebundelde-opruimingen", bundled_clean_ups::store);
    route.get("/sessies", sessions::index);
    route.post("/geopende-mappen/{key}", folder_openings::store);
    route.post("/gitkraken-openingen/{key}", git_client_openings::store);
    route.post("/geopende-sessies/{id}", session_openings::store);
    route.post("/gestarte-sessies", claude_starts::store);
    route.post("/gearchiveerde-kaarten", archived_cards::store);
    route.post("/teruggezette-kaarten", restored_cards::store);
    route.get("/opgeruimde-kopieen/create", loose_copy_clean_ups::create);
    route.post("/opgeruimde-kopieen", loose_copy_clean_ups::store);
    route.post("/opgeruimde-databases", loose_database_clean_ups::store);
    route.get("/zoeken", search::index);
    route.get("/spreukenboek", spellbook::index);
    route.get("/instellingen", settings::edit);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
