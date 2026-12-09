use crate::board::entities::CardKey;
use crate::board::policies::CardTaskEnum;

/// A card's work to start a Claude session for, as the board sends it.
#[laravel::input]
#[validate(anyone)]
pub struct ClaudeStartInput {
    #[validate(required)]
    card: String,
    task: CardTaskEnum,
}

/// A card's work to start a Claude session for.
pub struct ClaudeStartObject {
    pub key: CardKey,
    pub task: CardTaskEnum,
}

impl From<ClaudeStartInput> for ClaudeStartObject {
    fn from(input: ClaudeStartInput) -> Self {
        Self {
            key: CardKey(input.card),
            task: input.task,
        }
    }
}

/// A loose working copy to start a clean-up session for, as the board sends it.
#[laravel::input]
#[validate(anyone)]
pub struct LooseCopyCleanUpInput {
    #[validate(required)]
    project: String,
    #[validate(required)]
    name: String,
}

/// A loose working copy to start a clean-up session for, by its project and folder name.
pub struct LooseCopyCleanUpObject {
    pub project: String,
    pub name: String,
}

impl From<LooseCopyCleanUpInput> for LooseCopyCleanUpObject {
    fn from(input: LooseCopyCleanUpInput) -> Self {
        Self {
            project: input.project,
            name: input.name,
        }
    }
}
