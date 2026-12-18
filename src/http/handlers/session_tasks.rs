use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::board::actions::ShowBoardAction;
use crate::board::infrastructure::board_sources::BoardSources;
use crate::personal_work::PersonalWorkStore;
use crate::session::repositories::SessionRepository;

#[laravel::input]
#[validate(anyone)]
pub struct AssignSession {
    code: Option<String>,
}

pub async fn update(
    Params(id): Params<String>,
    work: Inject<PersonalWorkStore>,
    sources: Inject<BoardSources>,
    sessions: Inject<dyn SessionRepository>,
    Valid(input): Valid<AssignSession>,
) -> laravel::Result<Redirect> {
    if !sessions.all_open().await?.0.iter().any(|session| session.id.0 == id) {
        return Err(InvalidInput::new()
            .with("code", "Deze sessie is niet meer beschikbaar.")
            .into());
    }
    if let Some(code) = &input.code {
        let board = ShowBoardAction {
            now: laravel::now().timestamp(),
        }
        .handle(sources.object())
        .await?;
        if !board.cards.iter().any(|card| &card.key.0 == code)
            && !work.read().await?.tasks.iter().any(|task| &task.code == code)
        {
            return Err(InvalidInput::new()
                .with("code", "Deze taak is niet meer beschikbaar.")
                .into());
        }
    }
    work.link_session(id, input.code).await?;
    Ok(Redirect::back())
}
