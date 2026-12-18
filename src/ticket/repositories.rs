use async_trait::async_trait;

use crate::ticket::entities::{TicketEntityCollection, TicketKey};

#[async_trait]
pub trait TicketRepository: Send + Sync {
    /// Whether the address, e-mail address and token to reach the ticket system are set.
    fn is_connected(&self) -> bool;

    /// The tickets assigned to the user that are not done, most recently changed first; none when not connected.
    ///
    /// # Errors
    ///
    /// Returns an error when the ticket system cannot be reached or answers with an error.
    async fn assigned_open(&self) -> laravel::Result<TicketEntityCollection>;

    /// The keys among `ticket_keys` whose ticket Jira counts as done; keys Jira does not know are left out.
    ///
    /// # Errors
    ///
    /// Returns an error when the ticket system is not connected, cannot be reached or answers with an error.
    async fn done_among(&self, ticket_keys: &[TicketKey]) -> laravel::Result<Vec<TicketKey>>;
}
