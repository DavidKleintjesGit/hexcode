use laravel::time::Timestamp;
use serde::Serialize;

use crate::board::policies::{CardCheckEnum, CardColumnEnum, CardNextStepEnum, CardStateDecisionObject};
use crate::labels::age_label;

/// A card's key: its ticket key, or the working copy's or branch's name when no ticket is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardKey(pub String);

/// A card's working copy on disk.
pub struct CardCopyEntity {
    pub folder: String,
    /// Whether the working copy is the project's own folder.
    pub is_main: bool,
}

/// The Claude session that works on a card.
pub struct CardSessionEntity {
    pub title: String,
    pub active_at: Timestamp,
}

/// One piece of work on the board: a ticket, its branch, working copy and pull request together.
pub struct CardEntity {
    pub key: CardKey,
    pub project: String,
    pub title: String,
    pub description: String,
    pub branch: String,
    pub target: String,
    pub behind: u32,
    pub column: CardColumnEnum,
    pub state: CardStateDecisionObject,
    pub copy: Option<CardCopyEntity>,
    pub session: Option<CardSessionEntity>,
    pub ticket_url: Option<String>,
    pub pull_request_url: Option<String>,
}

/// A working copy in a `.worktrees` folder that belongs to no card on the board.
pub struct LooseCopyEntity {
    pub project: String,
    pub name: String,
    pub branch: String,
    pub folder: String,
    pub state: CardStateDecisionObject,
}

pub struct BoardEntity {
    pub cards: Vec<CardEntity>,
    pub loose_copies: Vec<LooseCopyEntity>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LooseCopyView {
    pub project: String,
    pub name: String,
    pub branch: String,
    pub folder: String,
    pub status: String,
    pub tone: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnView {
    pub name: &'static str,
    pub tone: &'static str,
    pub empty: &'static str,
    pub cards: Vec<CardView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardView {
    pub key: String,
    pub project: String,
    pub title: String,
    pub status: String,
    pub tone: &'static str,
    pub behind: Option<u32>,
    pub branch: String,
    pub target: String,
    pub copy: Option<CopyView>,
    pub checks: Vec<CheckView>,
    pub description: String,
    pub next: Option<NextView>,
    pub ticket_url: Option<String>,
    pub pull_request_url: Option<String>,
    pub can_summon: bool,
    pub session: Option<String>,
    pub session_age: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyView {
    pub folder: String,
    pub is_main: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckView {
    pub label: String,
    pub tone: &'static str,
    pub action: &'static str,
    pub href: Option<String>,
}

/// What has to happen next on a card, and whether that is up to the user or to someone else.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NextView {
    pub label: String,
    pub tone: &'static str,
    pub mine: bool,
    pub href: Option<String>,
}

impl CardEntity {
    /// Whether a working copy can be summoned: the card has none yet and its work is not merged.
    pub fn can_summon(&self) -> bool {
        self.copy.is_none() && self.column != CardColumnEnum::Done
    }

    /// Whether the next step on this card is the user's.
    pub fn waits_on_me(&self) -> bool {
        self.state.next.is_some_and(|next_step| next_step.is_mine())
    }

    pub fn to_view(&self, now: Timestamp) -> CardView {
        CardView {
            key: self.key.0.clone(),
            project: self.project.clone(),
            title: self.title.clone(),
            status: self.state.status.label(),
            tone: self.state.status.tone(),
            behind: (self.behind > 0).then_some(self.behind),
            branch: self.branch.clone(),
            target: self.target.clone(),
            copy: self.copy.as_ref().map(|copy_entity| CopyView {
                folder: copy_entity.folder.clone(),
                is_main: copy_entity.is_main,
            }),
            session: self.session.as_ref().map(|session_entity| session_entity.title.clone()),
            session_age: self
                .session
                .as_ref()
                .map(|session_entity| age_label(session_entity.active_at, now)),
            checks: self
                .state
                .checks
                .iter()
                .map(|check| CheckView {
                    label: check.label(),
                    tone: check.tone(),
                    action: check.action(),
                    href: matches!(check, CardCheckEnum::PullRequestOpen { .. })
                        .then(|| self.pull_request_url.clone())
                        .flatten(),
                })
                .collect(),
            description: self.description.clone(),
            next: self.state.next.map(|next_step| NextView {
                label: next_step.label(&self.target),
                tone: next_step.tone(),
                mine: next_step.is_mine(),
                href: (next_step == CardNextStepEnum::CleanUp).then(|| format!("/opruimen/{}", self.key.0)),
            }),
            ticket_url: self.ticket_url.clone(),
            pull_request_url: self.pull_request_url.clone(),
            can_summon: self.can_summon(),
        }
    }
}

impl BoardEntity {
    /// The number of cards whose next step is the user's.
    pub fn waiting_on_me(&self) -> usize {
        self.cards
            .iter()
            .filter(|card_entity| card_entity.waits_on_me())
            .count()
    }

    pub fn loose_copies_view(&self) -> Vec<LooseCopyView> {
        self.loose_copies
            .iter()
            .map(|loose_copy_entity| LooseCopyView {
                project: loose_copy_entity.project.clone(),
                name: loose_copy_entity.name.clone(),
                branch: loose_copy_entity.branch.clone(),
                folder: loose_copy_entity.folder.clone(),
                status: loose_copy_entity.state.status.label(),
                tone: loose_copy_entity.state.status.tone(),
            })
            .collect()
    }

    pub fn to_view(&self, now: Timestamp) -> Vec<ColumnView> {
        CardColumnEnum::ALL
            .into_iter()
            .map(|column| ColumnView {
                name: column.label(),
                tone: column.tone(),
                empty: column.empty_label(),
                cards: self
                    .cards
                    .iter()
                    .filter(|card_entity| card_entity.column == column)
                    .map(|card_entity| card_entity.to_view(now))
                    .collect(),
            })
            .collect()
    }
}

/// A source the board is built from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceEnum {
    Jira,
    Bitbucket,
    Sites,
    Sessions,
}

impl SourceEnum {
    pub fn label(self) -> &'static str {
        match self {
            Self::Jira => "Jira",
            Self::Bitbucket => "Bitbucket",
            Self::Sites => "Sites",
            Self::Sessions => "Sessies",
        }
    }
}

/// A source and whether it is set up.
pub struct SourceEntity {
    pub source: SourceEnum,
    pub connected: bool,
}

pub struct SourceEntityCollection(pub Vec<SourceEntity>);

/// The last round of fetching from every source the board is built from.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchView {
    pub updated: String,
    pub every_seconds: u32,
    pub sources: Vec<SourceView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceView {
    pub name: &'static str,
    pub connected: bool,
}

impl SourceEntity {
    pub fn to_view(&self) -> SourceView {
        SourceView {
            name: self.source.label(),
            connected: self.connected,
        }
    }
}

impl SourceEntityCollection {
    pub fn to_view(&self) -> Vec<SourceView> {
        self.0.iter().map(SourceEntity::to_view).collect()
    }
}
