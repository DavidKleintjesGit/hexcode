use std::path::{Path, PathBuf};

use serde::Serialize;

/// A folder Herd serves, and the address it serves it at.
pub struct SiteEntity {
    pub url: String,
    pub folder: PathBuf,
}

pub struct SiteEntityCollection(pub Vec<SiteEntity>);

/// A site as the board's page gets it back after making one.
#[derive(Serialize)]
pub struct SiteView {
    pub url: String,
}

impl SiteEntity {
    pub fn to_view(&self) -> SiteView {
        SiteView { url: self.url.clone() }
    }
}

impl SiteEntityCollection {
    /// The site that serves this folder; Windows paths compare without regard to case or slash.
    pub fn for_folder(&self, folder: &Path) -> Option<&SiteEntity> {
        let wanted = comparable(folder);
        self.0
            .iter()
            .find(|site_entity| comparable(&site_entity.folder) == wanted)
    }
}

fn comparable(folder: &Path) -> String {
    folder
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}
