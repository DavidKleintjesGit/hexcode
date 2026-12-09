use serde::Serialize;

use crate::archive::policies::ArchivedCardEnum;
use crate::board::entities::CardKey;

/// A card's record in the archive: whether it is archived, and the status it had when it was.
pub struct ArchiveRecordEntity {
    pub key: CardKey,
    pub archived: bool,
    pub status_at_archiving: String,
}

pub struct ArchiveRecordEntityCollection(pub Vec<ArchiveRecordEntity>);

/// An archived card on the board, and whether it changed since it was archived.
pub struct CardArchiveEntity {
    pub key: CardKey,
    pub state: ArchivedCardEnum,
}

pub struct CardArchiveEntityCollection(pub Vec<CardArchiveEntity>);

/// How an archived card shows on the board.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardArchiveView {
    pub changed: bool,
    pub label: &'static str,
}

impl CardArchiveEntityCollection {
    pub fn of(&self, key: &CardKey) -> Option<&CardArchiveEntity> {
        self.0
            .iter()
            .find(|card_archive_entity| &card_archive_entity.key == key)
    }

    pub fn is_archived(&self, key: &CardKey) -> bool {
        self.of(key).is_some()
    }
}

impl CardArchiveEntity {
    pub fn to_view(&self) -> CardArchiveView {
        CardArchiveView {
            changed: self.state == ArchivedCardEnum::Changed,
            label: self.state.label(),
        }
    }
}
