use async_trait::async_trait;

use crate::session::entities::{SessionEntity, SessionEntityCollection, SessionLogEntity};

#[async_trait]
pub trait SessionRepository: Send + Sync {
    /// Whether Claude Desktop's sessions folder exists.
    fn is_connected(&self) -> bool;

    /// Every session that is not archived in Claude Desktop, most recently active first.
    ///
    /// # Errors
    ///
    /// Returns an error when the sessions folder exists but cannot be read.
    async fn all_open(&self) -> laravel::Result<SessionEntityCollection>;
}

#[async_trait]
pub trait SessionLogRepository: Send + Sync {
    /// What the logs of a session and its sub-agents say about its answers, messages and tool results.
    ///
    /// # Errors
    ///
    /// Returns an error when a log exists but cannot be read.
    async fn get_by_session(&self, session_entity: &SessionEntity) -> laravel::Result<SessionLogEntity>;
}
