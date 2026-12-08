use crate::spellbook::entities::ScopeEntityCollection;
use crate::spellbook::repositories::SpellbookRepository;

/// Lists every rule and skill, globally and per project.
pub struct ListSpellbookAction;

impl ListSpellbookAction {
    /// # Errors
    ///
    /// Returns an error when the spellbook cannot be read from disk.
    pub async fn handle(
        self,
        spellbook_repository: &dyn SpellbookRepository,
    ) -> laravel::Result<ScopeEntityCollection> {
        spellbook_repository.all().await
    }
}
