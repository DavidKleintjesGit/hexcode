use std::path::{Path, PathBuf};

use async_trait::async_trait;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::process::Process;
use serde::Deserialize;

use crate::config::services::Sources;
use crate::disk::{file_name, folders_in};
use crate::site::entities::{SiteEntity, SiteEntityCollection};
use crate::site::repositories::SiteRepository;

/// Reads and makes sites through Laravel Herd: its Valet configuration, its folder of links and its CLI.
pub struct HerdSiteRepository {
    herd_path: Option<PathBuf>,
}

#[singleton(as = dyn SiteRepository)]
async fn herd_site_repository(sources: Section<Sources>) -> laravel::Result<HerdSiteRepository> {
    Ok(HerdSiteRepository {
        herd_path: sources
            .herd_path
            .as_ref()
            .filter(|herd_path| !herd_path.is_empty())
            .map(PathBuf::from),
    })
}

#[derive(Deserialize)]
struct ValetConfig {
    tld: String,
    #[serde(default)]
    paths: Vec<String>,
}

impl HerdSiteRepository {
    fn valet_path(&self) -> Option<PathBuf> {
        self.herd_path
            .as_ref()
            .map(|herd_path| herd_path.join("config").join("valet"))
    }

    async fn valet_config(valet_path: &Path) -> laravel::Result<ValetConfig> {
        let config_json = tokio::fs::read_to_string(valet_path.join("config.json")).await?;
        Ok(serde_json::from_str(&config_json)?)
    }

    async fn site(valet_path: &Path, tld: &str, name: &str, folder: PathBuf) -> laravel::Result<SiteEntity> {
        let host = format!("{}.{tld}", name.to_lowercase());
        let secured = tokio::fs::try_exists(valet_path.join("Certificates").join(format!("{host}.crt"))).await?;
        Ok(SiteEntity {
            url: format!("{}://{host}", if secured { "https" } else { "http" }),
            folder,
        })
    }
}

#[async_trait]
impl SiteRepository for HerdSiteRepository {
    async fn all(&self) -> laravel::Result<SiteEntityCollection> {
        let Some(valet_path) = self.valet_path() else {
            return Ok(SiteEntityCollection(Vec::new()));
        };
        let valet_config = Self::valet_config(&valet_path).await?;
        let links_path = valet_path.join("Sites");
        let mut site_entities = Vec::new();

        for parked_path in &valet_config.paths {
            let parked_path = PathBuf::from(parked_path);
            if parked_path == links_path || !tokio::fs::try_exists(&parked_path).await? {
                continue;
            }
            for folder in folders_in(&parked_path).await? {
                let name = file_name(&folder);
                site_entities.push(Self::site(&valet_path, &valet_config.tld, &name, folder).await?);
            }
        }

        if tokio::fs::try_exists(&links_path).await? {
            let mut entries = tokio::fs::read_dir(&links_path).await?;
            while let Some(entry) = entries.next_entry().await? {
                let Ok(folder) = tokio::fs::read_link(entry.path()).await else {
                    continue;
                };
                let name = entry.file_name().to_string_lossy().into_owned();
                site_entities.push(Self::site(&valet_path, &valet_config.tld, &name, folder).await?);
            }
        }

        Ok(SiteEntityCollection(site_entities))
    }

    async fn link(&self, folder: &Path, name: &str) -> laravel::Result<SiteEntity> {
        let (Some(herd_path), Some(valet_path)) = (&self.herd_path, self.valet_path()) else {
            return Err(laravel::Error::msg("Herd is not set up: HEXCODE_HERD_PATH is empty"));
        };
        let herd = herd_path.join("bin").join("herd.bat").to_string_lossy().into_owned();
        let result = Process::new(["cmd", "/c", herd.as_str(), "link", name])
            .path(folder)
            .run()
            .await?;
        if !result.successful() {
            return Err(laravel::Error::msg(format!(
                "herd link {name} failed: {}",
                result.error_output().trim()
            )));
        }
        let valet_config = Self::valet_config(&valet_path).await?;
        Self::site(&valet_path, &valet_config.tld, name, folder.to_path_buf()).await
    }
}
