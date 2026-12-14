use crate::board::entities::CardKey;
use crate::board::policies::{CardTaskEnum, CleanUpItemEnum, SummonKindEnum, SummonOptionEnum};
use crate::database::entities::DatabaseKey;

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

/// A loose working copy whose clean-up page is asked for.
#[laravel::query]
pub struct LooseCopyInput {
    project: String,
    name: String,
}

/// A loose working copy, by its project and folder name.
pub struct LooseCopyObject {
    pub project: String,
    pub name: String,
}

impl From<LooseCopyInput> for LooseCopyObject {
    fn from(input: LooseCopyInput) -> Self {
        Self {
            project: input.project,
            name: input.name,
        }
    }
}

/// What to clean up of a loose working copy, as its clean-up page sends it.
#[laravel::input]
#[validate(anyone)]
pub struct LooseCopyCleanUpInput {
    #[validate(required)]
    project: String,
    #[validate(required)]
    name: String,
    items: Vec<CleanUpItemEnum>,
}

/// What to clean up of a loose working copy.
pub struct LooseCopyCleanUpObject {
    pub loose_copy: LooseCopyObject,
    pub items: Vec<CleanUpItemEnum>,
}

impl From<LooseCopyCleanUpInput> for LooseCopyCleanUpObject {
    fn from(input: LooseCopyCleanUpInput) -> Self {
        Self {
            loose_copy: LooseCopyObject {
                project: input.project,
                name: input.name,
            },
            items: input.items,
        }
    }
}

/// The cards whose clean-up is asked for together, as `?cards=QL-1,QL-2`.
#[laravel::query]
pub struct BundledCleanUpPageInput {
    cards: String,
}

/// The cards to clean up together.
pub struct BundledCleanUpPageObject {
    pub keys: Vec<CardKey>,
}

impl From<BundledCleanUpPageInput> for BundledCleanUpPageObject {
    fn from(input: BundledCleanUpPageInput) -> Self {
        Self {
            keys: input
                .cards
                .split(',')
                .map(str::trim)
                .filter(|key| !key.is_empty())
                .map(|key| CardKey(key.to_owned()))
                .collect(),
        }
    }
}

/// The clean-ups of several cards, as the bundled clean-up page sends them.
#[laravel::input]
#[validate(anyone)]
pub struct BundledCleanUpInput {
    #[validate(required)]
    cards: Vec<CleanUpInput>,
}

/// The things of several cards' work to remove, in one Claude session.
pub struct BundledCleanUpObject {
    pub clean_up_objects: Vec<CleanUpObject>,
}

impl From<BundledCleanUpInput> for BundledCleanUpObject {
    fn from(input: BundledCleanUpInput) -> Self {
        Self {
            clean_up_objects: input.cards.into_iter().map(CleanUpObject::from).collect(),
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

/// The prompt to put in a session's message box when it opens, as the board sends it.
#[laravel::input]
#[validate(anyone)]
pub struct SessionOpeningInput {
    prompt: Option<String>,
}

/// What to hand a Code session when it opens: a prompt for its message box, or nothing.
pub struct SessionOpeningObject {
    pub prompt: Option<String>,
}

impl From<SessionOpeningInput> for SessionOpeningObject {
    fn from(input: SessionOpeningInput) -> Self {
        Self {
            prompt: input.prompt.filter(|prompt| !prompt.trim().is_empty()),
        }
    }
}

/// The loose databases chosen at the bottom of the board, each as `host:port/name`.
#[laravel::input]
#[validate(anyone)]
pub struct LooseDatabaseCleanUpInput {
    databases: Vec<String>,
}

/// The loose databases to remove.
pub struct LooseDatabaseCleanUpObject {
    pub databases: Vec<DatabaseKey>,
}

impl From<LooseDatabaseCleanUpInput> for LooseDatabaseCleanUpObject {
    fn from(input: LooseDatabaseCleanUpInput) -> Self {
        Self {
            databases: input.databases.into_iter().map(DatabaseKey).collect(),
        }
    }
}
