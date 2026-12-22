use crate::personal_work::{PersonalWork, apply_projects};
use laravel::time::{Timestamp, tz};

use crate::session::entities::{
    SessionEntityCollection, SessionId, SessionPeriodEnum, SessionUsageEntity, usage_amount,
};
use crate::session::repositories::{SessionLogRepository, SessionRepository};
use crate::session::usage::ClaudeUsage;
use crate::usage::entities::UsageMeasureEnum;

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
    pub measure: UsageMeasureEnum,
    /// The weight of a whole week's limit, from [`crate::usage::actions::EstimateWeekBudgetAction`].
    pub week_budget: Option<u64>,
}

impl ShowSessionUsageAction {
    /// # Errors
    ///
    /// Returns a 404 when no open session has this id, and an error when the sessions or logs cannot be read.
    pub async fn handle(
        self,
        session_repository: &dyn SessionRepository,
        session_log_repository: &dyn SessionLogRepository,
        claude_usage: &ClaudeUsage,
        personal_work: &PersonalWork,
    ) -> laravel::Result<SessionUsageEntity> {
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
        let (log, usage) = tokio::join!(
            session_log_repository.get_by_session(&session),
            claude_usage.for_sessions(&others)
        );
        let log = log?;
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
        Ok(SessionUsageEntity {
            task,
            log: shown,
            period,
            range,
            others: others
                .0
                .into_iter()
                .map(|other| {
                    let amount = usage.get(&other.id.0).map_or(0, |usage| {
                        usage
                            .kinds_per_model()
                            .map(|(model, kinds)| usage_amount(self.measure, model, kinds))
                            .sum()
                    });
                    (other, amount)
                })
                .collect(),
            session,
            measure: self.measure,
            week_budget: self.week_budget,
        })
    }
}
