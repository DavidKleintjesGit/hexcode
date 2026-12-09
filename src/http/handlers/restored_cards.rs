use laravel::prelude::*;

use crate::archive::actions::RestoreCardAction;
use crate::archive::objects::{CardArchiveInput, CardArchiveObject};
use crate::archive::repositories::ArchiveRepository;

pub async fn store(
    archive_repository: Inject<dyn ArchiveRepository>,
    Valid(input): Valid<CardArchiveInput>,
) -> laravel::Result<Redirect> {
    RestoreCardAction {
        card_archive_object: CardArchiveObject::from(input),
    }
    .handle(&*archive_repository)
    .await?;

    Ok(Redirect::back())
}
