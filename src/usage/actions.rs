use std::path::{Component, Path};

use laravel::time::{SignedDuration, Timestamp, tz};

use crate::personal_work::PersonalWork;
use crate::session::entities::SessionEntity;
use crate::session::repositories::SessionRepository;
use crate::ticket::entities::TicketKey;
use crate::usage::entities::{
    ClaudeRateLimitEntity, TokenRecordEntity, TokenRecordEntityCollection, UsageDayEntity, UsageLimitEntity,
    UsageMeasureEnum, UsageMeasurementEntity, UsageOverviewEntity, UsageRangeEntity, UsageShareEntity, UsageWeekEntity,
    model_family, tally,
};
use crate::usage::policies::{
    UsageEstimateFactsObject, UsageEstimatePolicy, UsagePaceFactsObject, UsagePacePolicy, UsageReadingEnum,
    UsageReadingFactsObject, UsageReadingObject, UsageReadingPolicy, UsageSampleObject,
};
use crate::usage::repositories::{
    ClaudeRateLimitRepository, TokenLogRepository, UsageCountObject, UsageMeasurementRepository, UsageWeekObject,
    UsageWeekRepository,
};
use crate::worktree::entities::ProjectEntityCollection;

const WEEK: SignedDuration = SignedDuration::from_hours(24 * 7);
const FIVE_HOURS: SignedDuration = SignedDuration::from_hours(5);
const QUARTER_HOUR: SignedDuration = SignedDuration::from_mins(15);
/// How many finished weeks the usage page offers to look back on.
const WEEKS_SHOWN: usize = 7;

/// Shows what Claude Code used in the current five-hour and week windows, against the estimated limits, next to
/// the finished weeks before them.
pub struct ShowUsageAction {
    pub now: Timestamp,
    /// How many weeks back the chosen week lies; `0` is the running week.
    pub weeks_back: usize,
    pub measure: UsageMeasureEnum,
}

impl ShowUsageAction {
    /// # Errors
    ///
    /// Returns an error when the measurements or the Claude Code logs cannot be read.
    pub async fn handle(
        self,
        claude_rate_limit_repository: &dyn ClaudeRateLimitRepository,
        usage_measurement_repository: &dyn UsageMeasurementRepository,
        usage_week_repository: &dyn UsageWeekRepository,
        token_log_repository: &dyn TokenLogRepository,
        project_entities: &ProjectEntityCollection,
        personal_work: &PersonalWork,
    ) -> laravel::Result<UsageOverviewEntity> {
        let now = self.now;
        let measure = self.measure;
        TakeClaudeRateLimitAction { now }
            .handle(
                claude_rate_limit_repository,
                usage_measurement_repository,
                token_log_repository,
            )
            .await?;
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
        let five_hour_reset = latest.map(|measurement| measurement.five_hour_resets_at);
        let five_hour_from = five_hour_reset.map_or(minus(now, FIVE_HOURS), |reset| minus(reset, FIVE_HOURS).min(now));

        // A finished week is stored once; one the store lacks is counted again from the logs.
        let mut weeks = usage_week_repository.all().await?.0;
        let missing_weeks: Vec<(Timestamp, Timestamp)> = match week_end {
            Some(_) => (1..=WEEKS_SHOWN)
                .filter_map(|back| {
                    let end = minus(week_start, WEEK * (back as i32 - 1));
                    let start = minus(end, WEEK);
                    let stored = weeks
                        .iter()
                        .any(|week| week.end.duration_since(end).abs() < SignedDuration::from_hours(1));
                    (!stored).then_some((start, end))
                })
                .collect(),
            None => Vec::new(),
        };
        // Today from local midnight to midnight.
        let zone = tz::TimeZone::system();
        let day_dates = [now.to_zoned_datetime(zone.clone()).date()];
        let day_bounds: Vec<(Timestamp, Timestamp)> = day_dates
            .iter()
            .filter_map(|date| {
                let start = date.to_zoned_datetime(zone.clone()).ok()?.timestamp();
                let end = date.tomorrow().ok()?.to_zoned_datetime(zone.clone()).ok()?.timestamp();
                Some((start, end))
            })
            .collect();
        // Weighed weeks are counted from the logs, which hold the price of every answer.
        let weighed_from = match measure {
            UsageMeasureEnum::Weight => minus(week_start, WEEK * WEEKS_SHOWN as i32),
            UsageMeasureEnum::Count => week_start,
        };
        let earliest = missing_weeks
            .last()
            .map_or(week_start, |(start, _)| *start)
            .min(five_hour_from)
            .min(weighed_from)
            .min(day_bounds.last().map_or(now, |(start, _)| *start));
        let mut records = token_log_repository.since(earliest).await?;
        records.0.sort_by_key(|record| record.at);
        let mut openings = token_log_repository
            .openings_since(minus(now, SignedDuration::from_hours(24 * 14)))
            .await?
            .0;
        openings.retain(|opening| opening.base > 0);
        openings.sort_by_key(|opening| std::cmp::Reverse(opening.at));
        let mut bases: std::collections::BTreeMap<String, (u64, usize)> = std::collections::BTreeMap::new();
        for opening in &openings {
            let entry = bases
                .entry(project_of(&opening.folder, project_entities, personal_work))
                .or_default();
            entry.0 += opening.base;
            entry.1 += 1;
        }
        let mut bases: Vec<(String, u64, usize)> = bases
            .into_iter()
            .map(|(project, (sum, sessions))| (project, sum / sessions as u64, sessions))
            .collect();
        bases.sort_by_key(|(_, base, _)| std::cmp::Reverse(*base));
        // The servers of the most recent sessions: whether they were loaded, how much their instructions
        // weigh and whether any of their tools was called.
        let recent = &openings[..openings.len().min(RECENT_SESSIONS)];
        let mut servers: std::collections::BTreeMap<String, (u64, usize, usize)> = std::collections::BTreeMap::new();
        for opening in recent {
            for (server, characters) in &opening.servers {
                let name = opening.server_names.get(server).unwrap_or(server).clone();
                let entry = servers.entry(name).or_default();
                entry.0 = entry.0.max(characters / 4);
                entry.1 += 1;
                entry.2 += usize::from(opening.servers_used.contains(server));
            }
        }
        let mut servers: Vec<(String, u64, usize, usize)> = servers
            .into_iter()
            .map(|(name, (size, loaded, used))| (name, size, loaded, used))
            .collect();
        servers.sort_by_key(|(_, _, loaded, used)| (*used, std::cmp::Reverse(*loaded)));
        let recent_sessions = recent.len();

        // Claude opens a five-hour window on the first answer after the previous window ended, so a window whose
        // reset passed is followed by the windows the logs opened since.
        let (five_hour_start, five_hour_end) = match five_hour_reset {
            Some(end) if end > now => (minus(end, FIVE_HOURS), Some(end)),
            Some(passed) => {
                let mut window_from = passed;
                let mut window = None;
                while let Some(opened) = records
                    .0
                    .iter()
                    .map(|record| record.at)
                    .filter(|at| *at >= window_from && *at <= now)
                    .min()
                {
                    let closes = opened.checked_add(FIVE_HOURS).unwrap_or(now);
                    if closes > now {
                        window = Some((opened, Some(closes)));
                        break;
                    }
                    window_from = closes;
                }
                window.unwrap_or((window_from, None))
            }
            None => (minus(now, FIVE_HOURS), None),
        };

        for (start, end) in missing_weeks {
            let week_records: Vec<&TokenRecordEntity> = records
                .0
                .iter()
                .filter(|record| record.at >= start && record.at < end)
                .collect();
            if week_records.is_empty() {
                continue;
            }
            let summary = summarise(
                &week_records,
                start,
                end,
                project_entities,
                personal_work,
                UsageMeasureEnum::Count,
            );
            let final_percent = measurements
                .iter()
                .rev()
                .find(|measurement| {
                    measurement.week_resets_at.duration_since(end).abs() < SignedDuration::from_hours(1)
                })
                .map(|measurement| measurement.week_percent);
            weeks.push(
                usage_week_repository
                    .create(UsageWeekObject {
                        final_percent,
                        ..summary
                    })
                    .await?,
            );
        }
        weeks.sort_by_key(|week| std::cmp::Reverse(week.end));
        weeks.retain(|week| week.end <= week_start);
        if measure == UsageMeasureEnum::Weight {
            weeks = weeks
                .iter()
                .filter_map(|week| {
                    let from = records.0.partition_point(|record| record.at < week.start);
                    let until = records.0.partition_point(|record| record.at < week.end);
                    let week_records: Vec<&TokenRecordEntity> = records.0[from..until].iter().collect();
                    (!week_records.is_empty()).then(|| {
                        let summary = summarise(
                            &week_records,
                            week.start,
                            week.end,
                            project_entities,
                            personal_work,
                            measure,
                        );
                        UsageWeekEntity {
                            start: summary.start,
                            end: summary.end,
                            tokens: summary.tokens,
                            final_percent: week.final_percent,
                            projects: summary.projects,
                            tickets: summary.tickets,
                            models: summary.models,
                            busiest_start: summary.busiest_start,
                            busiest_tokens: summary.busiest_tokens,
                            busiest_projects: summary.busiest_projects,
                            timeline: summary.timeline,
                        }
                    })
                })
                .collect();
        }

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

        let week_samples = weighed_samples(&measurements, &records, earliest, WEEK, |measurement| {
            (measurement.week_resets_at, measurement.week_percent)
        });
        let five_hour_samples = weighed_samples(&measurements, &records, earliest, FIVE_HOURS, |measurement| {
            (measurement.five_hour_resets_at, measurement.five_hour_percent)
        });
        let counted_samples = |sample: fn(&UsageMeasurementEntity) -> (u64, f64)| -> Vec<UsageSampleObject> {
            measurements
                .iter()
                .map(|measurement| {
                    let (tokens, percent) = sample(measurement);
                    UsageSampleObject { tokens, percent }
                })
                .collect()
        };
        let week_count = limit(
            "Week",
            week_start,
            week_end,
            records.total_between(week_start, now, UsageMeasureEnum::Count),
            counted_samples(|measurement| (measurement.week_tokens, measurement.week_percent)),
            now,
        );
        let week_weight = limit(
            "Week",
            week_start,
            week_end,
            records.total_between(week_start, now, UsageMeasureEnum::Weight),
            week_samples,
            now,
        );
        let five_hour_count = limit(
            "5 uur",
            five_hour_start,
            five_hour_end,
            records.total_between(five_hour_start, now, UsageMeasureEnum::Count),
            counted_samples(|measurement| (measurement.five_hour_tokens, measurement.five_hour_percent)),
            now,
        );
        let five_hour_weight = limit(
            "5 uur",
            five_hour_start,
            five_hour_end,
            records.total_between(five_hour_start, now, UsageMeasureEnum::Weight),
            five_hour_samples,
            now,
        );
        // How many tokens the weight left this week buys, were every answer of this week given by one model.
        let reach = week_weight
            .estimate
            .total
            .filter(|_| week_end.is_some())
            .map(|total| total.saturating_sub(week_weight.used))
            .map_or_else(Vec::new, |weight_left| {
                [("Sonnet", "claude-sonnet-5-5"), ("Opus", "claude-opus-5-5")]
                    .into_iter()
                    .map(|(family, model)| {
                        let tokens: u64 = week_records.iter().map(|record| record.tokens()).sum();
                        let weight: u64 = week_records.iter().map(|record| record.cost_as(model)).sum();
                        let reached = (weight_left as f64 * tokens as f64 / weight.max(1) as f64) as u64;
                        (family.to_owned(), reached)
                    })
                    .collect()
            });
        let current = summarise(&week_records, week_start, now, project_entities, personal_work, measure);
        let mut ordered: Vec<&TokenRecordEntity> = records.0.iter().collect();
        ordered.sort_by_key(|record| record.at);
        let days = day_bounds
            .into_iter()
            .map(|(start, end)| {
                let day_records: Vec<&TokenRecordEntity> = ordered
                    .iter()
                    .copied()
                    .filter(|record| record.at >= start && record.at < end)
                    .collect();
                UsageDayEntity {
                    start,
                    end,
                    timeline: count_up(&day_records, start, end.min(now), QUARTER_HOUR, measure),
                }
            })
            .collect();

        Ok(UsageOverviewEntity {
            now,
            projects: current.projects,
            tickets: current.tickets,
            models: current.models,
            five_hour_projects: tally(five_hour_records.iter().map(|record| {
                (
                    project_of(&record.folder, project_entities, personal_work),
                    record.amount(measure),
                )
            })),
            timeline: current.timeline,
            days,
            measurement_count: measurements.len(),
            last_measured_at: latest.map(|measurement| measurement.taken_at),
            measure,
            reach,
            bases,
            servers,
            recent_sessions,
            five_hour_count,
            five_hour_weight,
            week_count,
            week_weight,
            chosen_week: self.weeks_back.checked_sub(1).filter(|index| *index < weeks.len()),
            weeks,
        })
    }
}

/// Shows which sessions used the tokens of a stretch of time, most first.
pub struct ShowRangeSessionsAction {
    pub start: Timestamp,
    pub end: Timestamp,
    pub measure: UsageMeasureEnum,
}

impl ShowRangeSessionsAction {
    /// # Errors
    ///
    /// Returns an error when the Claude Code logs or the sessions cannot be read.
    pub async fn handle(
        self,
        token_log_repository: &dyn TokenLogRepository,
        session_repository: &dyn SessionRepository,
    ) -> laravel::Result<UsageRangeEntity> {
        let (records, sessions) =
            tokio::try_join!(token_log_repository.since(self.start), session_repository.all_open())?;
        let mut per_session: std::collections::HashMap<String, (u64, String)> = std::collections::HashMap::new();
        for record in records
            .0
            .iter()
            .filter(|record| record.at >= self.start && record.at <= self.end)
        {
            let entry = per_session
                .entry(record.session.clone().unwrap_or_default())
                .or_insert_with(|| {
                    let folder = record
                        .folder
                        .file_name()
                        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
                    (0, folder)
                });
            entry.0 += record.amount(self.measure);
        }
        let mut open = sessions.0;
        let mut found: Vec<(Option<SessionEntity>, String, u64)> = per_session
            .into_iter()
            .map(|(cli_id, (tokens, folder))| {
                let session = open
                    .iter()
                    .position(|session| session.cli_session_ids.contains(&cli_id))
                    .map(|position| open.swap_remove(position));
                let fallback = format!("{folder} · sessie {}", cli_id.chars().take(8).collect::<String>());
                (session, fallback, tokens)
            })
            .collect();
        // One Claude Desktop session can hold several Claude Code sessions.
        let mut merged: Vec<(Option<SessionEntity>, String, u64)> = Vec::new();
        for (session, fallback, tokens) in found.drain(..) {
            match merged.iter_mut().find(|(known, _, _)| {
                known.as_ref().map(|known| &known.id) == session.as_ref().map(|session| &session.id)
                    && session.is_some()
            }) {
                Some(known) => known.2 += tokens,
                None => merged.push((session, fallback, tokens)),
            }
        }
        merged.sort_by_key(|(_, _, tokens)| std::cmp::Reverse(*tokens));
        Ok(UsageRangeEntity {
            start: self.start,
            end: self.end,
            measure: self.measure,
            sessions: merged,
        })
    }
}

/// Counts the tokens of time-ordered answers up from `start`, one point per `step` until `until`.
fn count_up(
    ordered: &[&TokenRecordEntity],
    start: Timestamp,
    until: Timestamp,
    step: SignedDuration,
    measure: UsageMeasureEnum,
) -> Vec<(Timestamp, u64)> {
    let mut timeline = vec![(start, 0)];
    let mut running = 0;
    let mut records_left = ordered.iter().peekable();
    let mut moment = start;
    while moment < until {
        moment = moment.checked_add(step).unwrap_or(until).min(until);
        while let Some(record) = records_left.next_if(|record| record.at <= moment) {
            running += record.amount(measure);
        }
        timeline.push((moment, running));
    }
    timeline
}

/// Adds up the answers of one week: per project, ticket and model, the tokens counted up every hour and the
/// busiest five hours.
fn summarise(
    records: &[&TokenRecordEntity],
    start: Timestamp,
    until: Timestamp,
    project_entities: &ProjectEntityCollection,
    personal_work: &PersonalWork,
    measure: UsageMeasureEnum,
) -> UsageWeekObject {
    let mut ordered = records.to_vec();
    ordered.sort_by_key(|record| record.at);
    let timeline = count_up(&ordered, start, until, SignedDuration::from_hours(1), measure);

    let (mut busiest_from, mut busiest_until, mut busiest_tokens) = (0, 0, 0);
    let (mut window_from, mut window_tokens) = (0, 0);
    for (window_until, record) in ordered.iter().enumerate() {
        window_tokens += record.amount(measure);
        while ordered[window_from].at < minus(record.at, FIVE_HOURS) {
            window_tokens -= ordered[window_from].amount(measure);
            window_from += 1;
        }
        if window_tokens > busiest_tokens {
            (busiest_from, busiest_until, busiest_tokens) = (window_from, window_until, window_tokens);
        }
    }
    let busiest: &[&TokenRecordEntity] = if ordered.is_empty() {
        &[]
    } else {
        &ordered[busiest_from..=busiest_until]
    };
    let projects_of = |records: &[&TokenRecordEntity]| -> Vec<UsageShareEntity> {
        tally(records.iter().map(|record| {
            (
                project_of(&record.folder, project_entities, personal_work),
                record.amount(measure),
            )
        }))
    };

    UsageWeekObject {
        start,
        end: until,
        tokens: timeline.last().map_or(0, |(_, tokens)| *tokens),
        final_percent: None,
        projects: projects_of(&ordered),
        tickets: tally(
            ordered
                .iter()
                .filter_map(|record| task_of(record, personal_work).map(|task| (task, record.amount(measure)))),
        ),
        models: tally(
            ordered
                .iter()
                .filter(|record| !record.model.starts_with('<'))
                .map(|record| (model_family(&record.model), record.amount(measure))),
        ),
        busiest_start: busiest.first().map(|record| record.at),
        busiest_tokens,
        busiest_projects: projects_of(busiest),
        timeline,
    }
}

/// Stores what Claude Code last reported to the status line as a measurement, when it says something new.
pub struct TakeClaudeRateLimitAction {
    pub now: Timestamp,
}

impl TakeClaudeRateLimitAction {
    /// # Errors
    ///
    /// Returns an error when the report, the logs or the measurements cannot be read or written.
    pub async fn handle(
        self,
        claude_rate_limit_repository: &dyn ClaudeRateLimitRepository,
        usage_measurement_repository: &dyn UsageMeasurementRepository,
        token_log_repository: &dyn TokenLogRepository,
    ) -> laravel::Result<()> {
        let Some(ClaudeRateLimitEntity {
            reported_at,
            week_percent,
            week_resets_at,
            five_hour_percent,
            five_hour_resets_at,
        }) = claude_rate_limit_repository.latest().await?
        else {
            return Ok(());
        };
        let reported = UsageReadingObject {
            week_percent,
            week_resets_at,
            five_hour_percent,
            five_hour_resets_at,
        };
        let latest = usage_measurement_repository
            .all()
            .await?
            .0
            .last()
            .map(|measurement| UsageReadingObject {
                week_percent: measurement.week_percent,
                week_resets_at: measurement.week_resets_at,
                five_hour_percent: measurement.five_hour_percent,
                five_hour_resets_at: measurement.five_hour_resets_at,
            });
        if UsageReadingPolicy.decide(UsageReadingFactsObject { reported, latest }) == UsageReadingEnum::Known {
            return Ok(());
        }

        let taken_at = reported_at.min(self.now);
        let week_start = minus(week_resets_at, WEEK);
        let five_hour_start = minus(five_hour_resets_at, FIVE_HOURS);
        let records = token_log_repository.since(week_start.min(five_hour_start)).await?;
        usage_measurement_repository
            .create(UsageCountObject {
                taken_at,
                week_percent,
                five_hour_percent,
                week_resets_at,
                five_hour_resets_at,
                week_tokens: records.total_between(week_start, taken_at, UsageMeasureEnum::Count),
                five_hour_tokens: records.total_between(five_hour_start, taken_at, UsageMeasureEnum::Count),
            })
            .await?;
        Ok(())
    }
}

/// The weight used in each measured window up to the moment of its measurement, beside the percentage Claude
/// reported; a window that starts before `loaded_from` is left out, its logs not being read.
fn weighed_samples(
    measurements: &[UsageMeasurementEntity],
    records: &TokenRecordEntityCollection,
    loaded_from: Timestamp,
    window: SignedDuration,
    reading: impl Fn(&UsageMeasurementEntity) -> (Timestamp, f64),
) -> Vec<UsageSampleObject> {
    measurements
        .iter()
        .filter_map(|measurement| {
            let (resets_at, percent) = reading(measurement);
            let start = minus(resets_at, window);
            (start >= loaded_from).then(|| UsageSampleObject {
                tokens: records.total_between(start, measurement.taken_at, UsageMeasureEnum::Weight),
                percent,
            })
        })
        .collect()
}

/// Estimates the weight of a whole week's limit from what Claude reported, for pages that write weight as a
/// share of the week.
pub struct EstimateWeekBudgetAction {
    pub now: Timestamp,
}

impl EstimateWeekBudgetAction {
    /// # Errors
    ///
    /// Returns an error when the report, the measurements or the logs cannot be read.
    pub async fn handle(
        self,
        claude_rate_limit_repository: &dyn ClaudeRateLimitRepository,
        usage_measurement_repository: &dyn UsageMeasurementRepository,
        token_log_repository: &dyn TokenLogRepository,
    ) -> laravel::Result<Option<u64>> {
        TakeClaudeRateLimitAction { now: self.now }
            .handle(
                claude_rate_limit_repository,
                usage_measurement_repository,
                token_log_repository,
            )
            .await?;
        let measurements = usage_measurement_repository.all().await?.0;
        let Some(loaded_from) = measurements
            .iter()
            .map(|measurement| minus(measurement.week_resets_at, WEEK))
            .min()
        else {
            return Ok(None);
        };
        let records = token_log_repository.since(loaded_from).await?;
        let samples = weighed_samples(&measurements, &records, loaded_from, WEEK, |measurement| {
            (measurement.week_resets_at, measurement.week_percent)
        });
        Ok(UsageEstimatePolicy.decide(UsageEstimateFactsObject { samples }).total)
    }
}

/// How many of the most recent sessions the MCP servers are counted over.
const RECENT_SESSIONS: usize = 14;

fn minus(moment: Timestamp, duration: SignedDuration) -> Timestamp {
    moment.checked_sub(duration).unwrap_or(moment)
}

fn limit(
    name: &'static str,
    window_start: Timestamp,
    window_end: Option<Timestamp>,
    used: u64,
    samples: Vec<UsageSampleObject>,
    now: Timestamp,
) -> UsageLimitEntity {
    let estimate = UsageEstimatePolicy.decide(UsageEstimateFactsObject { samples });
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
