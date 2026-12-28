use std::collections::BTreeMap;

use crate::personal_work::{PersonalWork, apply_projects};
use laravel::time::{SignedDuration, Timestamp, tz};

use crate::session::entities::{
    SessionEntityCollection, SessionId, SessionPeriodEnum, SessionServerEntity, SessionUsageEntity, usage_amount,
};
use crate::session::repositories::{SessionLogRepository, SessionRepository};
use crate::session::usage::ClaudeUsage;
use crate::usage::entities::UsageMeasureEnum;
use crate::usage::repositories::TokenLogRepository;

/// How many of the most recent other sessions the MCP servers of a session are compared with.
const RECENT_SESSIONS: usize = 13;

/// Lists the sessions that are open in Claude Desktop.
pub struct ListSessionsAction;

impl ListSessionsAction {
    /// # Errors
    ///
    /// Returns an error when the sessions cannot be read.
    pub async fn handle(self, session_repository: &dyn SessionRepository) -> laravel::Result<SessionEntityCollection> {
        session_repository.all_open().await
    }
}

/// Shows where the tokens of one session went, next to the other sessions of its task.
pub struct ShowSessionUsageAction {
    pub session_id: SessionId,
    pub period: SessionPeriodEnum,
    /// The stretch dragged out on the timeline, which wins over `period`.
    pub chosen: Option<(Timestamp, Timestamp)>,
    pub now: Timestamp,
}

impl ShowSessionUsageAction {
    /// `None` while the Claude Code logs are still being read for the first time.
    ///
    /// # Errors
    ///
    /// Returns a 404 when no open session has this id, and an error when the sessions or logs cannot be read.
    pub async fn handle(
        self,
        session_repository: &dyn SessionRepository,
        session_log_repository: &dyn SessionLogRepository,
        claude_usage: &ClaudeUsage,
        personal_work: &PersonalWork,
        token_log_repository: &dyn TokenLogRepository,
    ) -> laravel::Result<Option<SessionUsageEntity>> {
        if !token_log_repository.ready().await {
            return Ok(None);
        }
        let mut sessions = session_repository.all_open().await?;
        apply_projects(personal_work, &mut sessions);
        let position = sessions
            .0
            .iter()
            .position(|session| session.id == self.session_id)
            .ok_or_else(|| laravel::abort(404))?;
        let session = sessions.0.remove(position);
        let task = personal_work.task_for(&session);
        let others = SessionEntityCollection(
            sessions
                .0
                .into_iter()
                .filter(|other| task.is_some() && personal_work.task_for(other) == task)
                .collect(),
        );
        let since = self
            .now
            .checked_sub(SignedDuration::from_hours(24 * 14))
            .unwrap_or(self.now);
        let (log, usage, openings) = tokio::join!(
            session_log_repository.get_by_session(&session),
            claude_usage.for_sessions(&others),
            token_log_repository.openings_since(since)
        );
        let log = log?;
        let mut openings = openings?.0;
        openings.sort_by_key(|opening| std::cmp::Reverse(opening.at));
        let (own, other_openings): (Vec<_>, Vec<_>) = openings.into_iter().partition(|opening| {
            opening
                .session
                .as_ref()
                .is_some_and(|cli_id| session.cli_session_ids.contains(cli_id))
        });
        let recent: Vec<_> = other_openings
            .into_iter()
            .filter(|opening| opening.base > 0)
            .take(RECENT_SESSIONS)
            .collect();
        // Per server name: its size and calls in this session, and in how many recent sessions it was loaded
        // and called.
        let mut servers: BTreeMap<String, SessionServerEntity> = BTreeMap::new();
        for opening in &own {
            for (server, characters) in &opening.servers {
                let name = opening.server_names.get(server).unwrap_or(server).clone();
                let entry = servers.entry(name.clone()).or_insert_with(|| SessionServerEntity {
                    name,
                    size: 0,
                    calls: 0,
                    loaded_elsewhere: 0,
                    used_elsewhere: 0,
                });
                entry.size = entry.size.max(characters / 4);
                entry.calls += opening.servers_used.get(server).copied().unwrap_or(0);
            }
        }
        for opening in &recent {
            for server in opening.servers.keys() {
                let name = opening.server_names.get(server).unwrap_or(server);
                if let Some(entry) = servers.get_mut(name) {
                    entry.loaded_elsewhere += 1;
                    entry.used_elsewhere += usize::from(opening.servers_used.contains_key(server));
                }
            }
        }
        let mut servers: Vec<SessionServerEntity> = servers.into_values().collect();
        servers.sort_by_key(|server| {
            (
                std::cmp::Reverse(server.calls),
                std::cmp::Reverse(server.used_elsewhere),
                server.name.to_lowercase(),
            )
        });
        let first = log.steps.iter().find_map(|step| step.at).unwrap_or(self.now);
        let last = log.steps.iter().rev().find_map(|step| step.at).unwrap_or(self.now);
        let (period, range) = match (self.chosen, self.period) {
            (Some((start, end)), _) if start < end => (SessionPeriodEnum::Chosen, (start, end)),
            (_, SessionPeriodEnum::Today) => {
                let midnight = self
                    .now
                    .to_zoned_datetime(tz::TimeZone::system())
                    .date()
                    .to_zoned_datetime(tz::TimeZone::system())
                    .map_or(first, |midnight| midnight.timestamp());
                (SessionPeriodEnum::Today, (midnight, self.now))
            }
            (_, SessionPeriodEnum::LastPrompt) => {
                let asked = log.prompts.iter().rev().find_map(|prompt| prompt.at).unwrap_or(first);
                (SessionPeriodEnum::LastPrompt, (asked, self.now.max(last)))
            }
            _ => (SessionPeriodEnum::All, (first, last)),
        };
        let shown = if period == SessionPeriodEnum::All {
            log
        } else {
            log.within(range.0, range.1)
        };
        Ok(Some(SessionUsageEntity {
            task,
            log: shown,
            period,
            range,
            others: others
                .0
                .into_iter()
                .map(|other| {
                    let (tokens, cost) = usage.get(&other.id.0).map_or((0, 0), |usage| {
                        usage.kinds_per_model().fold((0, 0), |(tokens, cost), (model, kinds)| {
                            (
                                tokens + kinds.total(),
                                cost + usage_amount(UsageMeasureEnum::Weight, model, kinds),
                            )
                        })
                    });
                    (other, tokens, cost)
                })
                .collect(),
            session,
            servers,
            recent_sessions: recent.len(),
        }))
    }
}
