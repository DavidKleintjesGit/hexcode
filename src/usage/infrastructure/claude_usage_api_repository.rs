use std::path::PathBuf;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::http::client;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::config::services::Sources;
use crate::usage::entities::{ClaudeRateLimitEntity, ClaudeSignInEntity};
use crate::usage::repositories::ClaudeRateLimitRepository;

/// The address Claude Code's own `/usage` reads the share of each limit from.
const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";

/// How long one answer is reused, so pages that open together ask Claude once.
const REUSE_FOR: Duration = Duration::from_secs(180);

/// How long an earlier answer stands in when Claude refuses to answer for a moment, as with too many requests.
const STAND_IN_FOR: Duration = Duration::from_secs(15 * 60);

/// The address Claude Code renews its sign-in at.
const TOKEN_URL: &str = "https://platform.claude.com/v1/oauth/token";

/// The OAuth client Claude Code signs in as.
const CLIENT_ID: &str = "9d1c250a-e61b-44d9-88ed-5944d1962f5e";

/// How long before it expires a sign-in is renewed.
const RENEW_BEFORE_MS: i64 = 5 * 60 * 1000;

/// Reads the share of each limit from Claude with the sign-in of Claude Code on this computer, which keeps it in
/// `.credentials.json` in the Claude home folder. A sign-in about to expire is renewed the way Claude Code renews
/// it, and written back to that file, so Claude Code goes on with the renewed one.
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
    refresh_token: Option<String>,
    /// Milliseconds since the epoch.
    expires_at: i64,
    /// Set by Claude Code when the sign-in has ended and a new `/login` is needed.
    #[serde(default)]
    login_ended: Option<String>,
}

#[derive(Serialize)]
struct RenewRequest<'a> {
    grant_type: &'a str,
    refresh_token: &'a str,
    client_id: &'a str,
}

#[derive(Deserialize)]
struct RenewAnswer {
    access_token: String,
    refresh_token: Option<String>,
    /// Seconds from now.
    expires_in: i64,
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
    /// Empty while the window has not started: no answer since the previous one closed.
    resets_at: Option<Timestamp>,
}

impl Window {
    /// The share used and the step it is given in: a tenth of a percent when precise, else whole percents.
    fn share(&self) -> (f64, f64) {
        self.utilization_precise
            .map_or((self.utilization, 1.0), |precise| (precise, 0.1))
    }
}

impl ClaudeUsageApiRepository {
    /// The sign-in Claude Code keeps on this computer, or `None` when it has none.
    async fn stored_sign_in(&self) -> laravel::Result<Option<SignIn>> {
        let Ok(bytes) = tokio::fs::read(&self.credentials).await else {
            return Ok(None);
        };
        Ok(serde_json::from_slice::<Credentials>(&bytes)?.claude_ai_oauth)
    }

    /// Renews `sign_in` and writes the renewed one into the credentials file, keeping every other field. When
    /// Claude Code renewed it in the meantime, its sign-in is used and the file is left as it is. `None` when
    /// there is no refresh token or Claude refuses it.
    async fn renew(&self, sign_in: &SignIn) -> laravel::Result<Option<SignIn>> {
        let Some(refresh_token) = &sign_in.refresh_token else {
            return Ok(None);
        };
        let response = client::post(TOKEN_URL)
            .json(RenewRequest {
                grant_type: "refresh_token",
                refresh_token,
                client_id: CLIENT_ID,
            })
            .accept_json()
            .await?;
        if !response.successful() {
            return Ok(None);
        }
        let answer: RenewAnswer = response.json()?;
        let renewed = SignIn {
            access_token: answer.access_token,
            refresh_token: answer.refresh_token.or_else(|| Some(refresh_token.clone())),
            expires_at: laravel::now().timestamp().as_millisecond() + answer.expires_in * 1000,
            login_ended: None,
        };

        let bytes = tokio::fs::read(&self.credentials).await?;
        let mut credentials: serde_json::Value = serde_json::from_slice(&bytes)?;
        let Some(stored) = credentials
            .get_mut("claudeAiOauth")
            .and_then(serde_json::Value::as_object_mut)
        else {
            return Ok(Some(renewed));
        };
        if stored.get("refreshToken").and_then(serde_json::Value::as_str) != Some(refresh_token.as_str()) {
            return self.stored_sign_in().await;
        }
        stored.insert("accessToken".into(), renewed.access_token.clone().into());
        stored.insert("refreshToken".into(), renewed.refresh_token.clone().into());
        stored.insert("expiresAt".into(), renewed.expires_at.into());
        let written = self.credentials.with_extension("json.hexcode");
        tokio::fs::write(&written, serde_json::to_vec(&credentials)?).await?;
        tokio::fs::rename(&written, &self.credentials).await?;
        Ok(Some(renewed))
    }
}

#[async_trait]
impl ClaudeRateLimitRepository for ClaudeUsageApiRepository {
    async fn sign_in(&self) -> laravel::Result<Option<ClaudeSignInEntity>> {
        Ok(self.stored_sign_in().await?.map(|sign_in| ClaudeSignInEntity {
            ended: sign_in.login_ended.is_some_and(|ended| !ended.is_empty()),
        }))
    }

    async fn latest(&self) -> laravel::Result<Option<ClaudeRateLimitEntity>> {
        let mut last = self.last.lock().await;
        if let Some((fetched, entity)) = last.as_ref()
            && fetched.elapsed() < REUSE_FOR
        {
            return Ok(Some(entity.clone()));
        }
        let reported_at = laravel::now().timestamp();
        let Some(sign_in) = self.stored_sign_in().await? else {
            return Ok(None);
        };
        let sign_in = if sign_in.expires_at - RENEW_BEFORE_MS <= reported_at.as_millisecond() {
            match self.renew(&sign_in).await? {
                Some(renewed) => renewed,
                None => return Ok(None),
            }
        } else {
            sign_in
        };
        let ask = |access_token: String| async move {
            client::get(USAGE_URL)
                .token(&access_token)
                .header("anthropic-beta", "oauth-2025-04-20")
                .accept_json()
                .await
        };
        let mut response = ask(sign_in.access_token.clone()).await?;
        // Claude can refuse a sign-in before the moment it was due to expire; a renewed one is tried once.
        if response.status() == 401 {
            let Some(renewed) = self.renew(&sign_in).await? else {
                return Err(laravel::Error::msg(
                    "usage endpoint refused the sign-in and renewing it failed",
                ));
            };
            response = ask(renewed.access_token).await?;
        }
        if !response.successful() {
            if let Some((fetched, entity)) = last.as_ref()
                && fetched.elapsed() < STAND_IN_FOR
            {
                return Ok(Some(entity.clone()));
            }
            return Err(laravel::Error::msg(format!(
                "usage endpoint answered {}",
                response.status()
            )));
        }
        let answer: UsageAnswer = response.json()?;
        // Claude leaves out a window that has not started, which is a window with nothing used yet.
        let unused = || Window {
            utilization: 0.0,
            utilization_precise: Some(0.0),
            resets_at: None,
        };
        let week = answer.seven_day.unwrap_or_else(unused);
        let five_hour = answer.five_hour.unwrap_or_else(unused);
        let (week_percent, week_step) = week.share();
        let (five_hour_percent, five_hour_step) = five_hour.share();
        // A window that has not started resets a whole window after the first answer, which can be now at the earliest.
        let unstarted = |length_hours: i64| {
            reported_at
                .checked_add(laravel::time::SignedDuration::from_hours(length_hours))
                .unwrap_or(reported_at)
        };
        let entity = ClaudeRateLimitEntity {
            reported_at,
            week_percent,
            week_resets_at: week.resets_at.unwrap_or_else(|| unstarted(24 * 7)),
            five_hour_percent,
            five_hour_resets_at: five_hour.resets_at.unwrap_or_else(|| unstarted(5)),
            step: week_step.max(five_hour_step),
        };
        *last = Some((Instant::now(), entity.clone()));
        Ok(Some(entity))
    }
}
