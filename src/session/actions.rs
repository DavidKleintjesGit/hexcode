use crate::session::entities::SessionEntityCollection;
use crate::session::repositories::SessionRepository;

/// Lists the sessions that are open in Claude Desktop.
pub struct ListSessionsAction;

impl ListSessionsAction {
    /// # Errors
    ///
    /// Returns an error when the sessions cannot be read.
    pub async fn handle(self, session_repository: &dyn SessionRepository) -> laravel::Result<SessionEntityCollection> {
        session_repository.all_open().await
    }
}
