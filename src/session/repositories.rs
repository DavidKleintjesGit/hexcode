use async_trait::async_trait;

use crate::session::entities::SessionEntityCollection;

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
