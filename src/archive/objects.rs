use crate::board::entities::CardKey;

/// A card to archive or bring back, as the board sends it.
#[laravel::input]
#[validate(anyone)]
pub struct CardArchiveInput {
    #[validate(required)]
    card: String,
}

/// A card to archive or bring back.
pub struct CardArchiveObject {
    pub key: CardKey,
}

impl From<CardArchiveInput> for CardArchiveObject {
    fn from(input: CardArchiveInput) -> Self {
        Self {
            key: CardKey(input.card),
        }
    }
}
