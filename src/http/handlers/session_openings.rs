use laravel::prelude::*;

use crate::desktop::actions::OpenSessionAction;
use crate::desktop::repositories::DesktopRepository;
use crate::session::entities::SessionId;
use crate::session::repositories::SessionRepository;

pub async fn store(
    Params(id): Params<String>,
    session_repository: Inject<dyn SessionRepository>,
    desktop_repository: Inject<dyn DesktopRepository>,
) -> laravel::Result<Redirect> {
    OpenSessionAction {
        session_id: SessionId(id),
    }
    .handle(&*session_repository, &*desktop_repository)
    .await?;

    Ok(Redirect::back())
}
