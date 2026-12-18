use std::path::{Component, Path};

use laravel::time::{SignedDuration, Timestamp, tz};
use laravel::validation::InvalidInput;

use crate::personal_work::PersonalWork;
use crate::ticket::entities::TicketKey;
use crate::usage::entities::{TokenRecordEntity, UsageLimitEntity, UsageMeasurementEntity, UsageOverviewEntity, tally};
use crate::usage::objects::UsageMeasurementObject;
use crate::usage::policies::{
    UsageEstimateFactsObject, UsageEstimatePolicy, UsagePaceFactsObject, UsagePacePolicy, UsageSampleObject,
};
use crate::usage::repositories::{TokenLogRepository, UsageCountObject, UsageMeasurementRepository};
use crate::worktree::entities::ProjectEntityCollection;

const WEEK: SignedDuration = SignedDuration::from_hours(24 * 7);
const FIVE_HOURS: SignedDuration = SignedDuration::from_hours(5);

/// Shows what Claude Code used in the current five-hour and week windows, against the estimated limits.
pub struct ShowUsageAction {
    pub now: Timestamp,
}

impl ShowUsageAction {
    /// # Errors
    ///
    /// Returns an error when the measurements or the Claude Code logs cannot be read.
    pub async fn handle(
        self,
        usage_measurement_repository: &dyn UsageMeasurementRepository,
        token_log_repository: &dyn TokenLogRepository,
        project_entities: &ProjectEntityCollection,
        personal_work: &PersonalWork,
    ) -> laravel::Result<UsageOverviewEntity> {
        let now = self.now;
        let measurements = usage_measurement_repository.all().await?.0;
        let latest = measurements.last();

        let week_end = latest.map(|measurement| {
            let mut end = measurement.week_resets_at;
            while end <= now {
                end = end.checked_add(WEEK).unwrap_or(now);
            }
            end
        });
        let week_start = week_end.map_or_else(|| minus(now, WEEK), |end| minus(end, WEEK));
        let five_hour_end = latest
            .map(|measurement| measurement.five_hour_resets_at)
            .filter(|end| *end > now);
        let five_hour_start = five_hour_end.map_or_else(|| minus(now, FIVE_HOURS), |end| minus(end, FIVE_HOURS));

        let records = token_log_repository.since(week_start.min(five_hour_start)).await?;
        let week_records: Vec<&TokenRecordEntity> = records
            .0
            .iter()
            .filter(|record| record.at >= week_start && record.at <= now)
            .collect();
        let five_hour_records: Vec<&TokenRecordEntity> = records
            .0
            .iter()
            .filter(|record| record.at >= five_hour_start && record.at <= now)
            .collect();

        let week = limit(
            "Week",
            week_start,
            week_end,
            records.total_between(week_start, now),
            &measurements,
            |measurement| (measurement.week_tokens, measurement.week_percent),
            now,
        );
        let five_hour = limit(
            "5 uur",
            five_hour_start,
            five_hour_end,
            records.total_between(five_hour_start, now),
            &measurements,
            |measurement| (measurement.five_hour_tokens, measurement.five_hour_percent),
            now,
        );

        let zone = tz::TimeZone::system();
        let first_day = week_start.to_zoned_datetime(zone.clone()).date();
        let today = now.to_zoned_datetime(zone.clone()).date();
        let mut days = Vec::new();
        let mut day = first_day;
        while day <= today {
            let start = day
                .to_zoned_datetime(zone.clone())
                .map(|zoned| zoned.timestamp())
                .unwrap_or(week_start);
            let tokens = week_records
                .iter()
                .filter(|record| record.at.to_zoned_datetime(zone.clone()).date() == day)
                .map(|record| record.tokens)
                .sum();
            days.push((start.max(week_start), tokens));
            let Ok(next) = day.tomorrow() else { break };
            day = next;
        }

        Ok(UsageOverviewEntity {
            now,
            projects: tally(week_records.iter().map(|record| {
                (
                    project_of(&record.folder, project_entities, personal_work),
                    record.tokens,
                )
            })),
            tickets: tally(
                week_records
                    .iter()
                    .filter_map(|record| task_of(record, personal_work).map(|task| (task, record.tokens))),
            ),
            models: tally(
                week_records
                    .iter()
                    .filter(|record| !record.model.starts_with('<'))
                    .map(|record| (model_family(&record.model), record.tokens)),
            ),
            five_hour_projects: tally(five_hour_records.iter().map(|record| {
                (
                    project_of(&record.folder, project_entities, personal_work),
                    record.tokens,
                )
            })),
            days,
            measurement_count: measurements.len(),
            last_measured_at: latest.map(|measurement| measurement.taken_at),
            five_hour,
            week,
        })
    }
}

/// Stores one reading of Claude's usage screen, with the tokens counted in both windows at this moment.
pub struct RecordUsageMeasurementAction {
    pub usage_measurement_object: UsageMeasurementObject,
    pub now: Timestamp,
}

impl RecordUsageMeasurementAction {
    /// # Errors
    ///
    /// Returns an error when a reset moment is not a valid date or time, or the logs or measurements cannot be
    /// read or written.
    pub async fn handle(
        self,
        usage_measurement_repository: &dyn UsageMeasurementRepository,
        token_log_repository: &dyn TokenLogRepository,
    ) -> laravel::Result<UsageMeasurementEntity> {
        let zone = tz::TimeZone::system();
        let week_resets_at = self
            .usage_measurement_object
            .week_resets_at
            .and_then(|moment| moment.to_zoned_datetime(zone.clone()).ok())
            .map(|zoned| zoned.timestamp())
            .ok_or_else(|| InvalidInput::new().with("week_resets_at", "Vul een datum en tijd in."))?;
        let five_hour_resets_at = self
            .usage_measurement_object
            .five_hour_resets_at
            .and_then(|time| {
                let today = self
                    .now
                    .to_zoned_datetime(zone.clone())
                    .date()
                    .to_datetime(time)
                    .to_zoned_datetime(zone.clone())
                    .ok()?;
                let moment = today.timestamp();
                Some(if moment <= self.now {
                    moment.checked_add(SignedDuration::from_hours(24)).ok()?
                } else {
                    moment
                })
            })
            .ok_or_else(|| InvalidInput::new().with("five_hour_resets_at", "Vul een tijd in."))?;

        let week_start = minus(week_resets_at, WEEK);
        let five_hour_start = minus(five_hour_resets_at, FIVE_HOURS);
        let records = token_log_repository.since(week_start.min(five_hour_start)).await?;
        usage_measurement_repository
            .create(
                self.usage_measurement_object,
                UsageCountObject {
                    taken_at: self.now,
                    week_resets_at,
                    five_hour_resets_at,
                    week_tokens: records.total_between(week_start, self.now),
                    five_hour_tokens: records.total_between(five_hour_start, self.now),
                },
            )
            .await
    }
}

fn minus(moment: Timestamp, duration: SignedDuration) -> Timestamp {
    moment.checked_sub(duration).unwrap_or(moment)
}

fn limit(
    name: &'static str,
    window_start: Timestamp,
    window_end: Option<Timestamp>,
    used: u64,
    measurements: &[UsageMeasurementEntity],
    sample: impl Fn(&UsageMeasurementEntity) -> (u64, f64),
    now: Timestamp,
) -> UsageLimitEntity {
    let estimate = UsageEstimatePolicy.decide(UsageEstimateFactsObject {
        samples: measurements
            .iter()
            .map(|measurement| {
                let (tokens, percent) = sample(measurement);
                UsageSampleObject { tokens, percent }
            })
            .collect(),
    });
    let pace = UsagePacePolicy.decide(UsagePaceFactsObject {
        used,
        total: estimate.total,
        window_start,
        window_end,
        now,
    });
    UsageLimitEntity {
        name,
        window_start,
        window_end,
        used,
        estimate,
        pace,
    }
}

/// The project a session folder belongs to: a known project or own project whose folder holds it, else its last
/// folder name before a working-copy folder.
fn project_of(folder: &Path, project_entities: &ProjectEntityCollection, personal_work: &PersonalWork) -> String {
    let known = project_entities
        .0
        .iter()
        .map(|project| (project.name.as_str(), project.path.as_path()))
        .chain(
            personal_work
                .projects
                .iter()
                .map(|project| (project.name.as_str(), project.folder.as_path())),
        )
        .filter(|(_, path)| starts_with_ignoring_case(folder, path))
        .max_by_key(|(_, path)| path.components().count());
    if let Some((name, _)) = known {
        return name.to_owned();
    }
    folder
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .take_while(|part| !part.starts_with('.'))
        .last()
        .unwrap_or_else(|| "Zonder project".to_owned())
}

fn starts_with_ignoring_case(folder: &Path, root: &Path) -> bool {
    let folder = folder.to_string_lossy().to_lowercase().replace('/', "\\");
    let root = root.to_string_lossy().to_lowercase().replace('/', "\\");
    !root.is_empty() && (folder == root || folder.starts_with(&format!("{}\\", root.trim_end_matches('\\'))))
}

/// The ticket or own task an answer was given for, read off the session's branch.
fn task_of(record: &TokenRecordEntity, personal_work: &PersonalWork) -> Option<String> {
    let branch = record.branch.as_deref()?;
    personal_work
        .tasks
        .iter()
        .find(|task| {
            task.branch.as_deref() == Some(branch)
                || branch
                    .split(|character: char| !character.is_ascii_alphanumeric() && character != '-')
                    .any(|part| part.eq_ignore_ascii_case(&task.code))
        })
        .map(|task| task.code.clone())
        .or_else(|| TicketKey::find_in(branch).map(|key| key.0))
}

fn model_family(model: &str) -> String {
    ["opus", "sonnet", "haiku", "fable"]
        .into_iter()
        .find(|family| model.contains(family))
        .map_or_else(
            || model.to_owned(),
            |family| {
                let mut name = family.to_owned();
                name[..1].make_ascii_uppercase();
                name
            },
        )
}
