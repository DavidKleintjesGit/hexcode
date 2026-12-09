use crate::board::entities::CardKey;
use crate::board::policies::{CardTaskEnum, CleanUpItemEnum, SummonKindEnum, SummonOptionEnum};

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

/// A summoning as chosen on the summon page.
#[laravel::input]
#[validate(anyone)]
pub struct SummonInput {
    #[validate(required)]
    card: String,
    kind: SummonKindEnum,
    options: Vec<SummonOptionEnum>,
}

/// A card's work to summon, and how.
pub struct SummonObject {
    pub key: CardKey,
    pub kind: SummonKindEnum,
    pub options: Vec<SummonOptionEnum>,
}

impl From<SummonInput> for SummonObject {
    fn from(input: SummonInput) -> Self {
        Self {
            key: CardKey(input.card),
            kind: input.kind,
            options: input.options,
        }
    }
}

/// A clean-up as chosen on the clean-up page.
#[laravel::input]
#[validate(anyone)]
pub struct CleanUpInput {
    #[validate(required)]
    card: String,
    items: Vec<CleanUpItemEnum>,
}

/// The things of a card's work to remove.
pub struct CleanUpObject {
    pub key: CardKey,
    pub items: Vec<CleanUpItemEnum>,
}

impl From<CleanUpInput> for CleanUpObject {
    fn from(input: CleanUpInput) -> Self {
        Self {
            key: CardKey(input.card),
            items: input.items,
        }
    }
}
