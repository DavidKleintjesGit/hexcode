use std::path::{Component, Path, PathBuf};

use async_trait::async_trait;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::time::Timestamp;
use serde::Deserialize;

use crate::config::services::Sources;
use crate::disk::{file_name, files_in};
use crate::session::entities::{SessionEntity, SessionEntityCollection, SessionId};
use crate::session::repositories::SessionRepository;

/// Reads the one JSON file per session that Claude Desktop writes for its Code tab.
pub struct DesktopSessionRepository {
    sessions_path: Option<PathBuf>,
    sites_path: PathBuf,
}

#[singleton(as = dyn SessionRepository)]
async fn desktop_session_repository(sources: Section<Sources>) -> laravel::Result<DesktopSessionRepository> {
    Ok(DesktopSessionRepository {
        sessions_path: sources.desktop_sessions_path.as_ref().map(PathBuf::from),
        sites_path: PathBuf::from(&sources.sites_path),
    })
}

/// The fields of Claude Desktop's session file that Hexcode reads.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DesktopSessionFile {
    session_id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    cwd: String,
    #[serde(default)]
    is_archived: bool,
    #[serde(default)]
    last_activity_at: i64,
    turn_open_at: Option<i64>,
    #[serde(default)]
    completed_turns: u32,
}

#[async_trait]
impl SessionRepository for DesktopSessionRepository {
    fn is_connected(&self) -> bool {
        self.sessions_path
            .as_ref()
            .is_some_and(|sessions_path| sessions_path.is_dir())
    }

    async fn all_open(&self) -> laravel::Result<SessionEntityCollection> {
        let Some(sessions_path) = &self.sessions_path else {
            return Ok(SessionEntityCollection(Vec::new()));
        };

        let mut session_entities = Vec::new();
        for session_path in files_in(sessions_path).await? {
            let session_file_name = file_name(&session_path);
            if !session_file_name.starts_with("local_") || !session_file_name.ends_with(".json") {
                continue;
            }
            let Ok(session_file) =
                serde_json::from_str::<DesktopSessionFile>(&tokio::fs::read_to_string(&session_path).await?)
            else {
                continue;
            };
            if session_file.is_archived {
                continue;
            }
            let (project, working_copy) = self.place_of(Path::new(&session_file.cwd));
            session_entities.push(SessionEntity {
                id: SessionId(session_file.session_id),
                title: session_file.title,
                project,
                working_copy,
                running: session_file.turn_open_at.is_some(),
                turns: session_file.completed_turns,
                last_activity_at: Timestamp::from_millisecond(session_file.last_activity_at)?,
            });
        }

        session_entities.sort_by_key(|session_entity| std::cmp::Reverse(session_entity.last_activity_at));
        Ok(SessionEntityCollection(session_entities))
    }
}

impl DesktopSessionRepository {
    /// The project a session's folder lies in, and its working copy when it lies in `.worktrees`.
    fn place_of(&self, folder: &Path) -> (Option<String>, Option<String>) {
        let Ok(relative) = folder.strip_prefix(&self.sites_path) else {
            return (None, None);
        };
        let parts: Vec<String> = relative
            .components()
            .filter_map(|component| match component {
                Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
                _ => None,
            })
            .collect();
        match parts.as_slice() {
            [project, worktrees, working_copy, ..] if worktrees == ".worktrees" => {
                (Some(project.clone()), Some(working_copy.clone()))
            }
            [project, ..] => (Some(project.clone()), None),
            [] => (None, None),
        }
    }
}
