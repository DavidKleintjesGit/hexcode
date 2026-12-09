use std::path::Path;

use async_trait::async_trait;

use crate::site::entities::{SiteEntity, SiteEntityCollection};

#[async_trait]
pub trait SiteRepository: Send + Sync {
    /// Every site Herd serves: the folders in its parked paths and the folders linked by name.
    ///
    /// # Errors
    ///
    /// Returns an error when Herd's configuration or its links cannot be read.
    async fn all(&self) -> laravel::Result<SiteEntityCollection>;

    /// Links a folder in Herd under a name, so Herd serves it at that name.
    ///
    /// # Errors
    ///
    /// Returns an error when Herd is not set up or `herd link` fails.
    async fn link(&self, folder: &Path, name: &str) -> laravel::Result<SiteEntity>;
}
