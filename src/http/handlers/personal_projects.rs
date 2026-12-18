use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::personal_work::{PersonalWorkStore, ProjectPreview, preview, project_folder, same_folder};
use crate::session::repositories::SessionRepository;
use crate::site::repositories::SiteRepository;
use crate::worktree::repositories::WorktreeRepository;

#[laravel::query]
pub struct PreviewProject {
    folder: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct NewProject {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, max_length(1000))]
    folder: String,
}

pub async fn show(
    sites: Inject<dyn SiteRepository>,
    sessions: Inject<dyn SessionRepository>,
    Query(input): Query<PreviewProject>,
) -> laravel::Result<Json<ProjectPreview>> {
    let folder = project_folder(&input.folder).await.ok_or_else(|| laravel::abort(404))?;
    Ok(Json(preview(&folder, &*sites, &sessions.all_open().await?).await?))
}

pub async fn store(
    work: Inject<PersonalWorkStore>,
    worktrees: Inject<dyn WorktreeRepository>,
    Valid(input): Valid<NewProject>,
) -> laravel::Result<Redirect> {
    let Some(folder) = project_folder(&input.folder).await else {
        return Err(InvalidInput::new()
            .with("folder", "Kies een bestaande lokale map.")
            .into());
    };
    if worktrees
        .projects()
        .await?
        .0
        .iter()
        .any(|project| project.name.eq_ignore_ascii_case(&input.name) && !same_folder(&project.path, &folder))
        || !work.add_project(input.name, folder).await?
    {
        return Err(InvalidInput::new().with("name", "Dit project bestaat al.").into());
    }
    Ok(Redirect::back())
}
