use laravel::prelude::*;

use crate::desktop::actions::OpenSessionAction;
use crate::desktop::objects::{SessionOpeningInput, SessionOpeningObject};
use crate::desktop::repositories::DesktopRepository;
use crate::session::entities::SessionId;
use crate::session::repositories::SessionRepository;

pub async fn store(
    Params(id): Params<String>,
    session_repository: Inject<dyn SessionRepository>,
    desktop_repository: Inject<dyn DesktopRepository>,
    Valid(input): Valid<SessionOpeningInput>,
) -> laravel::Result<Redirect> {
    OpenSessionAction {
        session_id: SessionId(id),
        session_opening_object: SessionOpeningObject::from(input),
    }
    .handle(&*session_repository, &*desktop_repository)
    .await?;

    Ok(Redirect::back())
}
