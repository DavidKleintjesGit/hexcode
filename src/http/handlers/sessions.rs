use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::session::actions::ListSessionsAction;
use crate::session::repositories::SessionRepository;

pub async fn index(session_repository: Inject<dyn SessionRepository>) -> laravel::Result<Page> {
    let session_entities = ListSessionsAction.handle(&*session_repository).await?;

    Ok(inertia::render(
        "Sessions/Index",
        props! { sessions => session_entities.to_view(laravel::now().timestamp()) },
    ))
}
