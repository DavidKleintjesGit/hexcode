use crate::board::entities::CardKey;

/// A card whose working copy gets a site, as the board sends it.
#[laravel::input]
#[validate(anyone)]
pub struct SiteLinkInput {
    #[validate(required)]
    card: String,
}

/// A card whose working copy gets a site.
pub struct SiteLinkObject {
    pub key: CardKey,
}

impl From<SiteLinkInput> for SiteLinkObject {
    fn from(input: SiteLinkInput) -> Self {
        Self {
            key: CardKey(input.card),
        }
    }
}
