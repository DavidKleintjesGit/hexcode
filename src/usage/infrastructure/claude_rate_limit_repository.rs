use std::path::PathBuf;

use async_trait::async_trait;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::time::Timestamp;
use serde::Deserialize;

use crate::config::services::Sources;
use crate::usage::entities::ClaudeRateLimitEntity;
use crate::usage::repositories::ClaudeRateLimitRepository;

/// Reads `rate-limits.json` in the Claude home folder, which the status line script writes on every turn
/// of a Claude Code session.
pub struct FileClaudeRateLimitRepository {
    path: PathBuf,
}

#[singleton(as = dyn ClaudeRateLimitRepository)]
async fn file_claude_rate_limit_repository(
    sources: Section<Sources>,
) -> laravel::Result<FileClaudeRateLimitRepository> {
    let home = sources
        .claude_home
        .as_ref()
        .filter(|path| !path.is_empty())
        .map_or_else(
            || std::env::home_dir().unwrap_or_default().join(".claude"),
            PathBuf::from,
        );
    Ok(FileClaudeRateLimitRepository {
        path: home.join("rate-limits.json"),
    })
}

#[derive(Deserialize)]
struct SavedLimits {
    saved_at: i64,
    rate_limits: RateLimits,
}

#[derive(Deserialize)]
struct RateLimits {
    five_hour: RateLimit,
    seven_day: RateLimit,
}

#[derive(Deserialize)]
struct RateLimit {
    used_percentage: f64,
    resets_at: i64,
}

#[async_trait]
impl ClaudeRateLimitRepository for FileClaudeRateLimitRepository {
    async fn latest(&self) -> laravel::Result<Option<ClaudeRateLimitEntity>> {
        let Ok(bytes) = tokio::fs::read(&self.path).await else {
            return Ok(None);
        };
        let json = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
        let saved: SavedLimits = serde_json::from_slice(json)?;
        Ok(Some(ClaudeRateLimitEntity {
            reported_at: Timestamp::from_second(saved.saved_at)?,
            week_percent: saved.rate_limits.seven_day.used_percentage,
            week_resets_at: Timestamp::from_second(saved.rate_limits.seven_day.resets_at)?,
            five_hour_percent: saved.rate_limits.five_hour.used_percentage,
            five_hour_resets_at: Timestamp::from_second(saved.rate_limits.five_hour.resets_at)?,
        }))
    }
}
