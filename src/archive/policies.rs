/// What happened to an archived card since it was archived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchivedCardEnum {
    Unchanged,
    Changed,
}

impl ArchivedCardEnum {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unchanged => "Gearchiveerd",
            Self::Changed => "Gewijzigd sinds archiveren",
        }
    }
}

pub struct ArchivedCardFactsObject {
    pub status_at_archiving: String,
    pub current_status: String,
}

/// Decides whether an archived card asks for a look again: its status line reads differently than when it
/// was archived.
pub struct ArchivedCardPolicy;

impl ArchivedCardPolicy {
    pub fn decide(&self, facts: ArchivedCardFactsObject) -> ArchivedCardEnum {
        if facts.status_at_archiving == facts.current_status {
            ArchivedCardEnum::Unchanged
        } else {
            ArchivedCardEnum::Changed
        }
    }
}
