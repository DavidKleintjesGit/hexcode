use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use async_trait::async_trait;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::time::Timestamp;
use serde::Deserialize;

use crate::config::services::Sources;
use crate::disk::{file_name, files_in};
use crate::session::entities::{SessionEntity, SessionEntityCollection, SessionId};
use crate::session::repositories::SessionRepository;

/// Reads the one JSON file per session that Claude Desktop writes for its Code tab. A file holds the
/// whole conversation and can run to megabytes, so each is parsed again only when it changed on disk.
pub struct DesktopSessionRepository {
    sessions_path: Option<PathBuf>,
    sites_path: PathBuf,
    parsed: Mutex<HashMap<PathBuf, (SystemTime, Option<DesktopSessionFile>)>>,
}

#[singleton(as = dyn SessionRepository)]
async fn desktop_session_repository(sources: Section<Sources>) -> laravel::Result<DesktopSessionRepository> {
    Ok(DesktopSessionRepository {
        sessions_path: sources.desktop_sessions_path.as_ref().map(PathBuf::from),
        sites_path: PathBuf::from(&sources.sites_path),
        parsed: Mutex::new(HashMap::new()),
    })
}

/// The fields of Claude Desktop's session file that Hexcode reads.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DesktopSessionFile {
    session_id: String,
    cli_session_id: Option<String>,
    last_assistant_cli_session_id: Option<String>,
    #[serde(default)]
    prior_cli_session_ids: Vec<String>,
    branch: Option<String>,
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
            let Some(session_file) = self.session_file(&session_path).await? else {
                continue;
            };
            if session_file.is_archived {
                continue;
            }
            let (project, working_copy) = self.place_of(Path::new(&session_file.cwd));
            let cli_session_ids = session_file
                .cli_session_id
                .into_iter()
                .chain(session_file.last_assistant_cli_session_id)
                .chain(session_file.prior_cli_session_ids)
                .filter(|id| !id.is_empty())
                .collect();
            session_entities.push(SessionEntity {
                id: SessionId(session_file.session_id),
                cli_session_ids,
                title: session_file.title,
                folder: PathBuf::from(&session_file.cwd),
                project,
                working_copy,
                branch: session_file.branch,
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
    /// The session file at a path, parsed once per change on disk; `None` when it is not a session.
    async fn session_file(&self, session_path: &Path) -> laravel::Result<Option<DesktopSessionFile>> {
        let modified_at = tokio::fs::metadata(session_path).await?.modified()?;
        if let Ok(parsed) = self.parsed.lock()
            && let Some((parsed_at, session_file)) = parsed.get(session_path)
            && *parsed_at == modified_at
        {
            return Ok(session_file.clone());
        }
        let session_file = serde_json::from_slice::<DesktopSessionFile>(&tokio::fs::read(session_path).await?).ok();
        if let Ok(mut parsed) = self.parsed.lock() {
            parsed.insert(session_path.to_path_buf(), (modified_at, session_file.clone()));
        }
        Ok(session_file)
    }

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
