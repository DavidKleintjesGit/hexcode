use std::sync::Arc;

use laravel::time::Timestamp;
use serde::Serialize;

use crate::board::entities::BoardEntity;
use crate::labels::age_label;
use crate::session::entities::SessionEntityCollection;
use crate::spellbook::entities::ScopeEntityCollection;

/// Everything the search spell can find, as it stands now.
pub struct SearchIndexEntity {
    pub board: Arc<BoardEntity>,
    pub sessions: SessionEntityCollection,
    pub scopes: ScopeEntityCollection,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchIndexView {
    pub cards: Vec<FoundCardView>,
    pub sessions: Vec<FoundSessionView>,
    pub spells: Vec<FoundSpellView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundCardView {
    pub key: String,
    pub title: String,
    pub project: String,
    pub status: String,
    pub tone: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundSessionView {
    pub id: String,
    pub name: String,
    pub project: String,
    pub age: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundSpellView {
    pub name: String,
    pub path: String,
    pub scope: String,
    pub kind: &'static str,
}

impl SearchIndexEntity {
    pub fn to_view(&self, now: Timestamp) -> SearchIndexView {
        SearchIndexView {
            cards: self
                .board
                .cards
                .iter()
                .map(|card_entity| FoundCardView {
                    key: card_entity.key.0.clone(),
                    title: card_entity.title.clone(),
                    project: card_entity.project.clone(),
                    status: card_entity.state.status.label(),
                    tone: card_entity.state.status.tone(),
                })
                .collect(),
            sessions: self
                .sessions
                .0
                .iter()
                .map(|session_entity| FoundSessionView {
                    id: session_entity.id.0.clone(),
                    name: session_entity.title.clone(),
                    project: session_entity.project.clone().unwrap_or_default(),
                    age: age_label(session_entity.last_activity_at, now),
                })
                .collect(),
            spells: self
                .scopes
                .0
                .iter()
                .flat_map(|scope_entity| {
                    let rules = scope_entity.rules.iter().map(|spell_entity| (spell_entity, "Regel"));
                    let skills = scope_entity.skills.iter().map(|spell_entity| (spell_entity, "Skill"));
                    rules.chain(skills).map(|(spell_entity, kind)| FoundSpellView {
                        name: spell_entity.name.clone(),
                        path: spell_entity.path.clone(),
                        scope: scope_entity.name.clone(),
                        kind,
                    })
                })
                .collect(),
        }
    }
}
