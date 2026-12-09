use async_trait::async_trait;

use crate::site::entities::SiteEntityCollection;

#[async_trait]
pub trait SiteRepository: Send + Sync {
    /// Every site Herd serves: the folders in its parked paths and the folders linked by name.
    ///
    /// # Errors
    ///
    /// Returns an error when Herd's configuration or its links cannot be read.
    async fn all(&self) -> laravel::Result<SiteEntityCollection>;
}
