use serde::Serialize;

/// A rule or skill file as it stands on disk.
pub struct SpellEntity {
    pub name: String,
    pub path: String,
    pub content: String,
}

/// One place that holds rules and skills: the global Claude folder or a project.
pub struct ScopeEntity {
    pub name: String,
    pub path: String,
    pub rules: Vec<SpellEntity>,
    pub skills: Vec<SpellEntity>,
}

pub struct ScopeEntityCollection(pub Vec<ScopeEntity>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpellView {
    pub name: String,
    pub path: String,
    pub content: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScopeView {
    pub name: String,
    pub path: String,
    pub rules: Vec<SpellView>,
    pub skills: Vec<SpellView>,
}

impl SpellEntity {
    pub fn to_view(&self) -> SpellView {
        SpellView {
            name: self.name.clone(),
            path: self.path.clone(),
            content: self.content.clone(),
        }
    }
}

impl ScopeEntity {
    pub fn to_view(&self) -> ScopeView {
        ScopeView {
            name: self.name.clone(),
            path: self.path.clone(),
            rules: self.rules.iter().map(SpellEntity::to_view).collect(),
            skills: self.skills.iter().map(SpellEntity::to_view).collect(),
        }
    }
}

impl ScopeEntityCollection {
    pub fn to_view(&self) -> Vec<ScopeView> {
        self.0.iter().map(ScopeEntity::to_view).collect()
    }
}
