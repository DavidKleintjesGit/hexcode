//! Stand-in data for the summon and dismissal screens, until their actions exist.

use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DismissalView {
    pub key: String,
    pub project: &'static str,
    pub title: &'static str,
    pub branch: String,
    pub folder: String,
    pub steps: Vec<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummonView {
    pub key: String,
    pub project: &'static str,
    pub title: &'static str,
    pub branch: String,
    pub site: String,
    pub steps: Vec<&'static str>,
}

pub fn summon(key: String) -> SummonView {
    let slug = key.to_lowercase();
    SummonView {
        branch: format!("feature/{key}"),
        site: format!("sales-{slug}.test"),
        key,
        project: "sales.consumind",
        title: "Belscript per campagne instelbaar maken",
        steps: vec![
            "Branch gemaakt vanaf master",
            "Packages geïnstalleerd",
            "Database gekopieerd",
            "Site gekoppeld",
            "Regels & skills meegegeven",
        ],
    }
}

pub fn dismissal(key: String) -> DismissalView {
    DismissalView {
        branch: format!("feature/{key}"),
        folder: format!(r"C:\Sites\partner.consumind\.worktrees\feature-{key}"),
        key,
        project: "partner.consumind",
        title: "Postcodecheck bij aanvraag",
        steps: vec![
            "Alles gepusht en gemerged",
            "Site ontkoppeld",
            "Database verwijderd",
            "Map weggehaald",
            "Branch verwijderd",
        ],
    }
}
