use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::personal_work::PersonalWorkStore;
use crate::session::repositories::SessionRepository;
use crate::worktree::repositories::WorktreeRepository;

#[laravel::input]
#[validate(anyone)]
pub struct NewTask {
    #[validate(required, max_length(100))]
    project: String,
    #[validate(required, max_length(255))]
    title: String,
    #[validate(max_length(10000))]
    description: Option<String>,
    #[validate(max_length(255))]
    branch: Option<String>,
    sessions: Vec<String>,
}

pub async fn store(
    work: Inject<PersonalWorkStore>,
    projects: Inject<dyn WorktreeRepository>,
    sessions: Inject<dyn SessionRepository>,
    Valid(input): Valid<NewTask>,
) -> laravel::Result<Redirect> {
    let open = sessions.all_open().await?;
    let known = work.read().await?;
    if input.sessions.iter().any(|id| {
        open.0
            .iter()
            .find(|session| session.id.0 == *id)
            .is_none_or(|session| known.task_for(session).is_some())
    }) {
        return Err(InvalidInput::new()
            .with("sessions", "Een gekozen sessie is niet meer beschikbaar.")
            .into());
    }
    if !work
        .add_task(
            input.project,
            input.title,
            input.description,
            input.branch,
            input.sessions,
            &projects.projects().await?.names(),
        )
        .await?
    {
        return Err(InvalidInput::new()
            .with("project", "Kies een bestaand project en beschikbare sessies.")
            .into());
    }
    Ok(Redirect::back())
}
