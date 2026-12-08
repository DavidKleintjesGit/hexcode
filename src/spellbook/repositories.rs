use async_trait::async_trait;

use crate::spellbook::entities::ScopeEntityCollection;

#[async_trait]
pub trait SpellbookRepository: Send + Sync {
    /// The global scope first, then every project that holds a rule or skill, by name.
    ///
    /// # Errors
    ///
    /// Returns an error when a folder that exists cannot be read.
    async fn all(&self) -> laravel::Result<ScopeEntityCollection>;
}
