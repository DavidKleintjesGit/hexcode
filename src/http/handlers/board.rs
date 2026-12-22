use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::board::infrastructure::board_sources::BoardSources;

use crate::archive::repositories::ArchiveRepository;
use crate::board::actions::ShowBoardPageAction;
use crate::personal_work::{PersonalWorkStore, apply_projects};
use crate::preference::actions::ShowBoardPreferenceAction;
use crate::preference::repositories::BoardPreferenceRepository;
use crate::session::usage::ClaudeUsage;

pub async fn index(
    board_sources: Inject<BoardSources>,
    archive_repository: Inject<dyn ArchiveRepository>,
    board_preference_repository: Inject<dyn BoardPreferenceRepository>,
    personal_work: Inject<PersonalWorkStore>,
    claude_usage: Inject<ClaudeUsage>,
) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let (board_entity, card_archive_entities) = ShowBoardPageAction { now }
        .handle(board_sources.object(), &*archive_repository)
        .await?;
    let board_preference_entity = ShowBoardPreferenceAction.handle(&*board_preference_repository).await?;
    let sources = board_sources.object();
    let (work, sessions, projects) = tokio::join!(
        personal_work.read(),
        sources.session_repository.all_open(),
        sources.worktree_repository.projects(),
    );
    let work = work?;
    let mut sessions = sessions.unwrap_or_else(|_| crate::session::entities::SessionEntityCollection(Vec::new()));
    apply_projects(&work, &mut sessions);
    let session_views = sessions.to_view(now);
    let session_tasks: std::collections::BTreeMap<_, _> = sessions
        .0
        .iter()
        .filter_map(|session| work.task_for(session).map(|task| (session.id.0.clone(), task)))
        .collect();
    let mut projects = projects.map_or_else(|_| Vec::new(), |projects| projects.names());
    projects.extend(work.projects.iter().map(|project| project.name.clone()));
    projects.sort();
    projects.dedup();

    Ok(inertia::render(
        "Board/Index",
        props! {
            building => !board_entity.built,
            columns => board_entity.to_view(now, &card_archive_entities),
            looseCopies => board_entity.loose_copies_view(),
            looseDatabases => board_entity.loose_databases_view(),
            preference => board_preference_entity.map(|board_preference_entity| board_preference_entity.to_view()),
            personalTasks => work.tasks,
            workProjects => projects,
            sessions => session_views,
            sessionTasks => session_tasks,
            usage => inertia::defer(async move || claude_usage.for_sessions(&sessions).await),
        },
    ))
}
