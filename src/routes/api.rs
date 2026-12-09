use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{board_preferences, open_comments, resolved_comments, review_rounds};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.get("/open-opmerkingen", open_comments::index);
    route.post("/opgeloste-opmerkingen", resolved_comments::store);
    route.post("/reviewrondes", review_rounds::store);
    route.post("/bordvoorkeuren", board_preferences::store);

    route.fallback(async || laravel::abort(404));
}
