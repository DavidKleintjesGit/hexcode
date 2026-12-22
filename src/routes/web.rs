use laravel::http::middleware::{PreventRequestForgery, Timeout};
use laravel::prelude::*;

use crate::http::handlers::{
    archived_cards, board, bundled_clean_ups, claude_starts, clean_ups, dismissals, editor_openings, folder_openings,
    git_client_openings, loose_copy_clean_ups, loose_database_clean_ups, restored_cards, search, session_openings,
    sessions, settings, spellbook, summons,
};
use crate::http::handlers::{personal_projects, personal_tasks, project_folder_choices, session_tasks};
use crate::http::handlers::{usage, usage_ranges, usage_summaries};

pub fn routes(route: &mut Router) {
    route.get("/", board::index);
    route.get("/opruimen", clean_ups::index);
    route.post("/opruimselecties", clean_ups::store);
    route.get("/oproepen/{key}", summons::create);
    route.post("/oproepen", summons::store);
    route.get("/opruimen/{key}", dismissals::create);
    route.post("/opruimen", dismissals::store);
    route.get("/gebundelde-opruimingen/create", bundled_clean_ups::create);
    route.post("/gebundelde-opruimingen", bundled_clean_ups::store);
    route.get("/sessies", sessions::index);
    // Right after a start these read every Claude Code log of the last weeks once, which can take longer than the
    // default limit.
    route
        .get("/sessies/{id}", sessions::show)
        .middleware(Timeout::after(2.minutes()));
    route
        .get("/verbruik", usage::index)
        .middleware(Timeout::after(2.minutes()));
    route
        .get("/verbruiksoverzichten", usage_summaries::index)
        .middleware(Timeout::after(2.minutes()));
    route
        .get("/verbruiksperiodes", usage_ranges::index)
        .middleware(Timeout::after(2.minutes()));
    route.get("/projectmapkeuzes/create", project_folder_choices::create);
    route.get("/eigen-projecten/voorvertoning", personal_projects::show);
    route.post("/eigen-projecten", personal_projects::store);
    route.post("/eigen-taken", personal_tasks::store);
    route.patch("/sessies/{id}/taak", session_tasks::update);
    route.post("/geopende-mappen/{key}", folder_openings::store);
    route.post("/gitkraken-openingen/{key}", git_client_openings::store);
    route.post("/phpstorm-openingen/{key}", editor_openings::store);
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
