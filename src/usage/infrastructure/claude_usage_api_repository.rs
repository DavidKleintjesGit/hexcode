use std::path::PathBuf;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::http::client;
use laravel::time::Timestamp;
use serde::Deserialize;
use tokio::sync::Mutex;

use crate::config::services::Sources;
use crate::usage::entities::ClaudeRateLimitEntity;
use crate::usage::repositories::ClaudeRateLimitRepository;

/// The address Claude Code's own `/usage` reads the share of each limit from.
const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";

/// How long one answer is reused, so pages that open together ask Claude once.
const REUSE_FOR: Duration = Duration::from_secs(60);

/// Reads the share of each limit from Claude with the sign-in of Claude Code on this computer, which keeps it in
/// `.credentials.json` in the Claude home folder. The sign-in is only read: Claude Code renews it itself.
pub struct ClaudeUsageApiRepository {
    credentials: PathBuf,
    last: Mutex<Option<(Instant, ClaudeRateLimitEntity)>>,
}

#[singleton(as = dyn ClaudeRateLimitRepository)]
async fn claude_usage_api_repository(sources: Section<Sources>) -> laravel::Result<ClaudeUsageApiRepository> {
    let home = sources
        .claude_home
        .as_ref()
        .filter(|path| !path.is_empty())
        .map_or_else(
            || std::env::home_dir().unwrap_or_default().join(".claude"),
            PathBuf::from,
        );
    Ok(ClaudeUsageApiRepository {
        credentials: home.join(".credentials.json"),
        last: Mutex::new(None),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Credentials {
    claude_ai_oauth: Option<SignIn>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SignIn {
    access_token: String,
    /// Milliseconds since the epoch.
    expires_at: i64,
}

#[derive(Deserialize)]
struct UsageAnswer {
    five_hour: Option<Window>,
    seven_day: Option<Window>,
}

#[derive(Deserialize)]
struct Window {
    utilization: f64,
    utilization_precise: Option<f64>,
    resets_at: Timestamp,
}

impl Window {
    /// The share used and the step it is given in: a tenth of a percent when precise, else whole percents.
    fn share(&self) -> (f64, f64) {
        self.utilization_precise
            .map_or((self.utilization, 1.0), |precise| (precise, 0.1))
    }
}

#[async_trait]
impl ClaudeRateLimitRepository for ClaudeUsageApiRepository {
    async fn latest(&self) -> laravel::Result<Option<ClaudeRateLimitEntity>> {
        let mut last = self.last.lock().await;
        if let Some((fetched, entity)) = last.as_ref()
            && fetched.elapsed() < REUSE_FOR
        {
            return Ok(Some(entity.clone()));
        }
        let Ok(bytes) = tokio::fs::read(&self.credentials).await else {
            return Ok(None);
        };
        let Some(sign_in) = serde_json::from_slice::<Credentials>(&bytes)?.claude_ai_oauth else {
            return Ok(None);
        };
        let reported_at = laravel::now().timestamp();
        if sign_in.expires_at <= reported_at.as_millisecond() {
            return Ok(None);
        }
        let response = client::get(USAGE_URL)
            .token(&sign_in.access_token)
            .header("anthropic-beta", "oauth-2025-04-20")
            .accept_json()
            .await?;
        if !response.successful() {
            return Err(laravel::Error::msg(format!(
                "usage endpoint answered {}",
                response.status()
            )));
        }
        let answer: UsageAnswer = response.json()?;
        let (Some(week), Some(five_hour)) = (answer.seven_day, answer.five_hour) else {
            return Ok(None);
        };
        let (week_percent, week_step) = week.share();
        let (five_hour_percent, five_hour_step) = five_hour.share();
        let entity = ClaudeRateLimitEntity {
            reported_at,
            week_percent,
            week_resets_at: week.resets_at,
            five_hour_percent,
            five_hour_resets_at: five_hour.resets_at,
            step: week_step.max(five_hour_step),
        };
        *last = Some((Instant::now(), entity.clone()));
        Ok(Some(entity))
    }
}
