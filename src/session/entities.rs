use std::path::PathBuf;

use laravel::time::Timestamp;
use serde::Serialize;

use crate::labels::age_label;

/// Claude Desktop's id of a session, such as `local_b8356c35-…`.
#[derive(Clone, PartialEq, Eq)]
pub struct SessionId(pub String);

/// The id of the Claude CLI conversation behind a Claude Desktop session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CliSessionId(pub String);

/// A Code session in Claude Desktop.
pub struct SessionEntity {
    pub id: SessionId,
    pub cli_session_id: Option<CliSessionId>,
    pub title: String,
    pub folder: PathBuf,
    pub project: Option<String>,
    pub working_copy: Option<String>,
    pub running: bool,
    pub turns: u32,
    pub last_activity_at: Timestamp,
}

pub struct SessionEntityCollection(pub Vec<SessionEntity>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub id: String,
    pub name: String,
    pub project: String,
    pub branch: String,
    pub running: bool,
    pub turns: u32,
    pub age: String,
}

impl SessionEntity {
    pub fn to_view(&self, now: Timestamp) -> SessionView {
        SessionView {
            id: self.id.0.clone(),
            name: self.title.clone(),
            project: self.project.clone().unwrap_or_default(),
            branch: self.working_copy.clone().unwrap_or_default(),
            running: self.running,
            turns: self.turns,
            age: age_label(self.last_activity_at, now),
        }
    }
}

impl SessionEntityCollection {
    pub fn to_view(&self, now: Timestamp) -> Vec<SessionView> {
        self.0
            .iter()
            .map(|session_entity| session_entity.to_view(now))
            .collect()
    }
}
