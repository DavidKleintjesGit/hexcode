use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use laravel::time::{SignedDuration, Timestamp, tz};

use crate::personal_work::PersonalWork;
use crate::session::entities::SessionEntity;
use crate::session::repositories::SessionRepository;
use crate::ticket::entities::TicketKey;
use crate::usage::entities::{
    ClaudeRateLimitEntity, TokenRecordEntity, TokenRecordEntityCollection, UsageDayEntity, UsageLimitEntity,
    UsageLimitHistoryEntity, UsageMeasureEnum, UsageMeasurementEntity, UsageOverviewEntity, UsageRangeEntity,
    UsageReleaseEntity, UsageShareEntity, UsageWeekEntity, kind_totals, model_family, tally,
};
use crate::usage::policies::{
    UsageEstimateFactsObject, UsageEstimatePolicy, UsageLimitChangeFactsObject, UsageLimitChangePolicy,
    UsageMeasuringFactsObject, UsageMeasuringPolicy, UsagePaceFactsObject, UsagePacePolicy, UsageReadEnum,
    UsageReadingEnum, UsageReadingFactsObject, UsageReadingObject, UsageReadingPolicy, UsageReleaseObject,
    UsageResetEnum, UsageResetFactsObject, UsageResetPolicy, UsageSampleObject,
};
use crate::usage::repositories::{
    ClaudeRateLimitRepository, TokenLogRepository, UsageCountObject, UsageMeasurementRepository,
    UsageModelTokensObject, UsageWeekObject, UsageWeekRepository,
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
    /// `None` while the Claude Code logs are still being read for the first time.
    ///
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
    ) -> laravel::Result<Option<UsageOverviewEntity>> {
        if !token_log_repository.ready().await {
            return Ok(None);
        }
        let now = self.now;
        let measure = self.measure;
        let project_folders = ProjectFolders::new(project_entities, personal_work);
        let read = TakeClaudeRateLimitAction { now }
            .handle(
                claude_rate_limit_repository,
                usage_measurement_repository,
                token_log_repository,
            )
            .await?;
        let measurements = usage_measurement_repository.all().await?.0;
        let latest = measurements.last();
        let measuring = UsageMeasuringPolicy.decide(UsageMeasuringFactsObject {
            read,
            measured_recently: latest.is_some_and(|measurement| {
                now.duration_since(measurement.taken_at)
                    < SignedDuration::from_mins(UsageMeasuringPolicy::RECENT_MINUTES)
            }),
            sign_in_ended: claude_rate_limit_repository
                .sign_in()
                .await?
                .map(|sign_in| sign_in.ended),
        });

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
                &project_folders,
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
                            &project_folders,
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
                            kinds: kind_totals(week_records.iter().map(|record| (record.model.as_str(), record.kinds))),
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

        let week_counted = counted_week_samples(&measurements);
        let five_hour_counted = counted_five_hour_samples(&measurements);
        let weighed = |window: SignedDuration, reading: fn(&UsageMeasurementEntity) -> (Timestamp, f64)| {
            window_samples(&measurements, reading, |baseline, measurement| {
                let start = minus(reading(measurement).0, window);
                (start >= earliest).then(|| {
                    records.total_between(
                        baseline.map_or(start, |(baseline, _)| baseline.taken_at),
                        measurement.taken_at,
                        UsageMeasureEnum::Weight,
                    )
                })
            })
        };
        let week_weighed = weighed(WEEK, |measurement| {
            (measurement.week_resets_at, measurement.week_percent)
        });
        let five_hour_weighed = weighed(FIVE_HOURS, |measurement| {
            (measurement.five_hour_resets_at, measurement.five_hour_percent)
        });
        let week_from = counted_from(week_start, week_end, &week_counted, &records);
        let five_hour_from = counted_from(five_hour_start, five_hour_end, &five_hour_counted, &records);
        // The share Claude last showed for the running window, with the tokens counted in it up to that moment.
        let measured = |window_end: Option<Timestamp>,
                        from: Timestamp,
                        reading: fn(&UsageMeasurementEntity) -> (Timestamp, f64),
                        measure: UsageMeasureEnum| {
            let window_end = window_end?;
            measurements
                .iter()
                .rev()
                .find(|measurement| same_reset(reading(measurement).0, window_end))
                .map(|measurement| {
                    (
                        reading(measurement).1,
                        records.total_between(from, measurement.taken_at, measure),
                    )
                })
        };
        let week_reading: fn(&UsageMeasurementEntity) -> (Timestamp, f64) =
            |measurement| (measurement.week_resets_at, measurement.week_percent);
        let five_hour_reading: fn(&UsageMeasurementEntity) -> (Timestamp, f64) =
            |measurement| (measurement.five_hour_resets_at, measurement.five_hour_percent);
        let week_count = limit(
            "Week",
            week_from,
            week_end,
            records.total_between(week_from, now, UsageMeasureEnum::Count),
            measured(week_end, week_from, week_reading, UsageMeasureEnum::Count),
            samples_of(&week_counted),
            now,
        );
        let week_weight = limit(
            "Week",
            week_from,
            week_end,
            records.total_between(week_from, now, UsageMeasureEnum::Weight),
            measured(week_end, week_from, week_reading, UsageMeasureEnum::Weight),
            samples_of(&week_weighed),
            now,
        );
        let five_hour_count = limit(
            "5 uur",
            five_hour_from,
            five_hour_end,
            records.total_between(five_hour_from, now, UsageMeasureEnum::Count),
            measured(
                five_hour_end,
                five_hour_from,
                five_hour_reading,
                UsageMeasureEnum::Count,
            ),
            samples_of(&five_hour_counted),
            now,
        );
        let five_hour_weight = limit(
            "5 uur",
            five_hour_from,
            five_hour_end,
            records.total_between(five_hour_from, now, UsageMeasureEnum::Weight),
            measured(
                five_hour_end,
                five_hour_from,
                five_hour_reading,
                UsageMeasureEnum::Weight,
            ),
            samples_of(&five_hour_weighed),
            now,
        );
        // How many tokens the weight left this week buys, were every answer of this week given by one model.
        let reach = week_weight
            .estimate
            .total
            .filter(|_| week_end.is_some())
            .map(|total| {
                total.saturating_sub(UsageLimitEntity::used_by_share(
                    week_weight.used,
                    week_weight.measured,
                    Some(total),
                ))
            })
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
        let current = summarise(&week_records, week_start, now, &project_folders, personal_work, measure);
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

        let limit_history = limit_history(&measurements, &records, week_end, now);

        Ok(Some(UsageOverviewEntity {
            now,
            limit_history,
            projects: current.projects,
            tickets: current.tickets,
            models: current.models,
            five_hour_projects: tally(five_hour_records.iter().map(|record| {
                (
                    project_folders.project_of(&record.folder),
                    record.tokens(),
                    record.cost(),
                )
            })),
            kinds: kind_totals(week_records.iter().map(|record| (record.model.as_str(), record.kinds))),
            timeline: current.timeline,
            days,
            measurement_count: measurements.len(),
            last_measured_at: latest.map(|measurement| measurement.taken_at),
            measure,
            reach,
            five_hour_count,
            five_hour_weight,
            week_count,
            week_weight,
            chosen_week: self.weeks_back.checked_sub(1).filter(|index| *index < weeks.len()),
            weeks,
            measuring,
        }))
    }
}

/// Shows which sessions used the tokens of a stretch of time, most first.
pub struct ShowRangeSessionsAction {
    pub start: Timestamp,
    pub end: Timestamp,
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
        let mut per_session: std::collections::HashMap<String, (u64, u64, String)> = std::collections::HashMap::new();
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
                    (0, 0, folder)
                });
            entry.0 += record.tokens();
            entry.1 += record.cost();
        }
        let mut open = sessions.0;
        let mut found: Vec<(Option<SessionEntity>, String, u64, u64)> = per_session
            .into_iter()
            .map(|(cli_id, (tokens, cost, folder))| {
                let session = open
                    .iter()
                    .position(|session| session.cli_session_ids.contains(&cli_id))
                    .map(|position| open.swap_remove(position));
                let fallback = format!("{folder} · sessie {}", cli_id.chars().take(8).collect::<String>());
                (session, fallback, tokens, cost)
            })
            .collect();
        // One Claude Desktop session can hold several Claude Code sessions.
        let mut merged: Vec<(Option<SessionEntity>, String, u64, u64)> = Vec::new();
        for (session, fallback, tokens, cost) in found.drain(..) {
            match merged.iter_mut().find(|(known, _, _, _)| {
                known.as_ref().map(|known| &known.id) == session.as_ref().map(|session| &session.id)
                    && session.is_some()
            }) {
                Some(known) => {
                    known.2 += tokens;
                    known.3 += cost;
                }
                None => merged.push((session, fallback, tokens, cost)),
            }
        }
        merged.sort_by_key(|(_, _, _, cost)| std::cmp::Reverse(*cost));
        Ok(UsageRangeEntity {
            start: self.start,
            end: self.end,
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
    project_folders: &ProjectFolders,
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
                project_folders.project_of(&record.folder),
                record.tokens(),
                record.cost(),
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
                .filter_map(|record| task_of(record, personal_work).map(|task| (task, record.tokens(), record.cost()))),
        ),
        models: tally(
            ordered
                .iter()
                .filter(|record| !record.model.starts_with('<'))
                .map(|record| (model_family(&record.model), record.tokens(), record.cost())),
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
    /// Whether Claude's limits could be read, stored or not.
    ///
    /// # Errors
    ///
    /// Returns an error when the logs or the measurements cannot be read or written.
    pub async fn handle(
        self,
        claude_rate_limit_repository: &dyn ClaudeRateLimitRepository,
        usage_measurement_repository: &dyn UsageMeasurementRepository,
        token_log_repository: &dyn TokenLogRepository,
    ) -> laravel::Result<UsageReadEnum> {
        // A page still shows what was measured before when Claude cannot be reached.
        let reported = claude_rate_limit_repository
            .latest()
            .await
            .inspect_err(|error| tracing::warn!(%error, "Claude's limits not read"));
        let Ok(Some(ClaudeRateLimitEntity {
            reported_at,
            week_percent,
            week_resets_at,
            five_hour_percent,
            five_hour_resets_at,
            step,
        })) = reported
        else {
            return Ok(UsageReadEnum::Unread);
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
            return Ok(UsageReadEnum::Read);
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
                week_weight: records.total_between(week_start, taken_at, UsageMeasureEnum::Weight),
                five_hour_weight: records.total_between(five_hour_start, taken_at, UsageMeasureEnum::Weight),
                step,
                week_models: model_tokens(&records, week_start, taken_at),
                five_hour_models: model_tokens(&records, five_hour_start, taken_at),
            })
            .await?;
        Ok(UsageReadEnum::Read)
    }
}

/// The tokens each model gave from `from` up to `until`, by kind.
fn model_tokens(
    records: &TokenRecordEntityCollection,
    from: Timestamp,
    until: Timestamp,
) -> Vec<UsageModelTokensObject> {
    let mut model_tokens_objects: Vec<UsageModelTokensObject> = Vec::new();
    for record in records
        .0
        .iter()
        .filter(|record| record.at >= from && record.at <= until)
    {
        match model_tokens_objects
            .iter_mut()
            .find(|model_tokens_object| model_tokens_object.model == record.model)
        {
            Some(model_tokens_object) => model_tokens_object.kinds.add(record.kinds),
            None => model_tokens_objects.push(UsageModelTokensObject {
                model: record.model.clone(),
                kinds: record.kinds,
            }),
        }
    }
    model_tokens_objects
}

/// One measurement read as a sample of the limit of its window.
struct WindowSample<'a> {
    measurement: &'a UsageMeasurementEntity,
    resets_at: Timestamp,
    /// The first measurement after a reset taken in this window, with its share; the sample counts from it.
    baseline: Option<(&'a UsageMeasurementEntity, f64)>,
    sample: UsageSampleObject,
}

/// Every measurement as a sample of its window: the share and the amount from the start of the window, or, after
/// a reset taken inside the window, from the first measurement after it, as Claude counts from the reset. A
/// measurement whose amount is unknown is left out.
fn window_samples<'a>(
    measurements: &'a [UsageMeasurementEntity],
    reading: impl Fn(&UsageMeasurementEntity) -> (Timestamp, f64),
    amount: impl Fn(Option<(&UsageMeasurementEntity, f64)>, &UsageMeasurementEntity) -> Option<u64>,
) -> Vec<WindowSample<'a>> {
    let mut window_samples = Vec::new();
    let mut previous: Option<(Timestamp, f64)> = None;
    let mut baseline: Option<(&UsageMeasurementEntity, f64)> = None;
    for measurement in measurements {
        let (resets_at, percent) = reading(measurement);
        let reset = previous.map(|(previous_resets_at, previous_percent)| {
            UsageResetPolicy.decide(UsageResetFactsObject {
                previous_resets_at,
                previous_percent,
                resets_at,
                percent,
            })
        });
        match reset {
            Some(UsageResetEnum::Reset) => baseline = Some((measurement, percent)),
            Some(UsageResetEnum::NewWindow) => baseline = None,
            Some(UsageResetEnum::Continued) | None => {}
        }
        previous = Some((resets_at, percent));
        if let Some(tokens) = amount(baseline, measurement) {
            window_samples.push(WindowSample {
                measurement,
                resets_at,
                baseline,
                sample: UsageSampleObject {
                    tokens,
                    percent: percent - baseline.map_or(0.0, |(_, baseline_percent)| baseline_percent),
                    step: measurement.step,
                },
            });
        }
    }
    window_samples
}

fn counted_week_samples(measurements: &[UsageMeasurementEntity]) -> Vec<WindowSample<'_>> {
    window_samples(
        measurements,
        |measurement| (measurement.week_resets_at, measurement.week_percent),
        |baseline, measurement| {
            Some(
                measurement
                    .week_tokens
                    .saturating_sub(baseline.map_or(0, |(baseline, _)| baseline.week_tokens)),
            )
        },
    )
}

fn counted_five_hour_samples(measurements: &[UsageMeasurementEntity]) -> Vec<WindowSample<'_>> {
    window_samples(
        measurements,
        |measurement| (measurement.five_hour_resets_at, measurement.five_hour_percent),
        |baseline, measurement| {
            Some(
                measurement
                    .five_hour_tokens
                    .saturating_sub(baseline.map_or(0, |(baseline, _)| baseline.five_hour_tokens)),
            )
        },
    )
}

/// The latest sample of each limit: a window, or the part of it after a reset.
fn samples_of(window_samples: &[WindowSample]) -> Vec<UsageSampleObject> {
    let mut latest: Vec<&WindowSample> = Vec::new();
    for window_sample in window_samples {
        let opened_at = |sample: &WindowSample| sample.baseline.map(|(baseline, _)| baseline.taken_at);
        match latest.last_mut() {
            Some(last)
                if same_reset(last.resets_at, window_sample.resets_at)
                    && opened_at(last) == opened_at(window_sample) =>
            {
                *last = window_sample;
            }
            _ => latest.push(window_sample),
        }
    }
    latest.iter().map(|window_sample| window_sample.sample).collect()
}

/// Whether a reset reported for a window is the reset `end` of the window looked at.
fn same_reset(resets_at: Timestamp, end: Timestamp) -> bool {
    resets_at.duration_since(end).abs() < SignedDuration::from_hours(1)
}

/// The moment the current window counts from: its start, or the reset taken inside it. That reset lies before the
/// first measurement after it, by as many tokens as the share of that measurement stands for.
fn counted_from(
    window_start: Timestamp,
    window_end: Option<Timestamp>,
    window_samples: &[WindowSample],
    records: &TokenRecordEntityCollection,
) -> Timestamp {
    let Some(window_end) = window_end else {
        return window_start;
    };
    let Some((baseline, baseline_percent)) = window_samples
        .iter()
        .rev()
        .find(|window_sample| same_reset(window_sample.resets_at, window_end))
        .and_then(|window_sample| window_sample.baseline)
    else {
        return window_start;
    };
    let Some(total) = UsageEstimatePolicy
        .decide(UsageEstimateFactsObject {
            samples: samples_of(window_samples),
        })
        .total
    else {
        return baseline.taken_at;
    };
    let before_reset = (total as f64 * baseline_percent / 100.0) as u64;
    let mut counted = 0;
    let mut moment = baseline.taken_at;
    for record in records
        .0
        .iter()
        .rev()
        .filter(|record| record.at <= baseline.taken_at && record.at >= window_start)
    {
        if counted >= before_reset {
            break;
        }
        counted += record.tokens();
        moment = record.at;
    }
    moment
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
        let week_weighed = window_samples(
            &measurements,
            |measurement| (measurement.week_resets_at, measurement.week_percent),
            |baseline, measurement| {
                Some(records.total_between(
                    baseline.map_or(minus(measurement.week_resets_at, WEEK), |(baseline, _)| {
                        baseline.taken_at
                    }),
                    measurement.taken_at,
                    UsageMeasureEnum::Weight,
                ))
            },
        );
        Ok(UsageEstimatePolicy
            .decide(UsageEstimateFactsObject {
                samples: samples_of(&week_weighed),
            })
            .total)
    }
}

/// How many weeks and five-hour windows the history of a limit shows.
const RELEASES_SHOWN: usize = 8;
const FIVE_HOURS_SHOWN: usize = 12;

/// What Claude released in the last weeks, and in the last measured five-hour windows, each window judged by its
/// latest measurement.
fn limit_history(
    measurements: &[UsageMeasurementEntity],
    records: &TokenRecordEntityCollection,
    week_end: Option<Timestamp>,
    now: Timestamp,
) -> UsageLimitHistoryEntity {
    let week_counted = counted_week_samples(measurements);
    let five_hour_counted = counted_five_hour_samples(measurements);
    // A window gives one release per limit it held: the one it opened with and one for each reset taken inside it.
    let releases = |start: Timestamp, end: Timestamp, window_samples: &[WindowSample]| {
        let in_window: Vec<&WindowSample> = window_samples
            .iter()
            .filter(|window_sample| same_reset(window_sample.resets_at, end))
            .collect();
        let mut limits: Vec<Option<Timestamp>> = vec![None];
        for window_sample in &in_window {
            let opened_at = window_sample.baseline.map(|(baseline, _)| baseline.taken_at);
            if !limits.contains(&opened_at) {
                limits.push(opened_at);
            }
        }
        let last = limits.len() - 1;
        limits
            .iter()
            .enumerate()
            .map(|(index, opened_at)| {
                let measured = in_window.iter().rev().find(|window_sample| {
                    window_sample.baseline.map(|(baseline, _)| baseline.taken_at) == *opened_at
                        && UsageEstimatePolicy::counts(&window_sample.sample)
                });
                UsageReleaseEntity {
                    start,
                    current: end > now && index == last,
                    after_reset: index,
                    tokens: measured.map(|window_sample| {
                        (window_sample.sample.tokens as f64 / (window_sample.sample.percent / 100.0)).round() as u64
                    }),
                    margin: measured.map_or(0.0, |window_sample| {
                        window_sample.measurement.step / 2.0 / window_sample.sample.percent
                    }),
                }
            })
            .collect::<Vec<UsageReleaseEntity>>()
    };
    let mut weeks: Vec<UsageReleaseEntity> = week_end.map_or_else(Vec::new, |week_end| {
        (0..RELEASES_SHOWN)
            .rev()
            .flat_map(|back| {
                let end = minus(week_end, WEEK * back as i32);
                releases(minus(end, WEEK), end, &week_counted)
            })
            .collect()
    });
    weeks.drain(..weeks.len().saturating_sub(RELEASES_SHOWN));
    // Claude opens a five-hour window on the first answer after the previous one closed; a measured window takes
    // the reset Claude reported, which falls on the hour.
    let mut windows: Vec<(Timestamp, Timestamp)> = Vec::new();
    for record in &records.0 {
        if windows.last().is_none_or(|(_, end)| record.at >= *end) {
            windows.push((record.at, record.at.checked_add(FIVE_HOURS).unwrap_or(record.at)));
        }
    }
    windows.drain(..windows.len().saturating_sub(FIVE_HOURS_SHOWN));
    let mut five_hours: Vec<UsageReleaseEntity> = windows
        .iter()
        .flat_map(|(start, end)| {
            let reported_end = measurements
                .iter()
                .map(|measurement| measurement.five_hour_resets_at)
                .find(|resets_at| resets_at.duration_since(*end).abs() < SignedDuration::from_hours(1))
                .unwrap_or(*end);
            let mut window_releases = releases(minus(reported_end, FIVE_HOURS), reported_end, &five_hour_counted);
            if window_releases.iter().all(|release| release.tokens.is_none()) {
                for release in &mut window_releases {
                    release.start = *start;
                }
            }
            window_releases
        })
        .collect();
    five_hours.drain(..five_hours.len().saturating_sub(FIVE_HOURS_SHOWN));
    let changes = |releases: &[UsageReleaseEntity]| {
        UsageLimitChangePolicy.decide(UsageLimitChangeFactsObject {
            releases: releases
                .iter()
                .map(|release| {
                    release.tokens.map(|tokens| UsageReleaseObject {
                        tokens,
                        margin: release.margin,
                    })
                })
                .collect(),
        })
    };
    UsageLimitHistoryEntity {
        week_change: changes(&weeks),
        five_hour_change: changes(&five_hours),
        weeks,
        five_hours,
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
    measured: Option<(f64, u64)>,
    samples: Vec<UsageSampleObject>,
    now: Timestamp,
) -> UsageLimitEntity {
    let estimate = UsageEstimatePolicy.decide(UsageEstimateFactsObject { samples });
    let pace = UsagePacePolicy.decide(UsagePaceFactsObject {
        used: UsageLimitEntity::used_by_share(used, measured, estimate.total),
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
        measured,
        estimate,
        pace,
    }
}

/// The project a session folder belongs to: a known project or own project whose folder holds it, else its last
/// folder name before a working-copy folder. Each folder is looked up once.
struct ProjectFolders {
    /// The name and lower-case folder of every project, ending in a separator, deepest first.
    roots: Vec<(String, String)>,
    found: RefCell<HashMap<PathBuf, String>>,
}

impl ProjectFolders {
    fn new(project_entities: &ProjectEntityCollection, personal_work: &PersonalWork) -> Self {
        let mut roots: Vec<(String, String)> = project_entities
            .0
            .iter()
            .map(|project| (project.name.as_str(), project.path.as_path()))
            .chain(
                personal_work
                    .projects
                    .iter()
                    .map(|project| (project.name.as_str(), project.folder.as_path())),
            )
            .filter_map(|(name, path)| {
                let root = comparable(path);
                let root = root.trim_end_matches('\\');
                (!root.is_empty()).then(|| (name.to_owned(), format!("{root}\\")))
            })
            .collect();
        roots.sort_by_key(|(_, root)| std::cmp::Reverse(root.matches('\\').count()));
        Self {
            roots,
            found: RefCell::new(HashMap::new()),
        }
    }

    fn project_of(&self, folder: &Path) -> String {
        if let Some(project) = self.found.borrow().get(folder) {
            return project.clone();
        }
        let inside = format!("{}\\", comparable(folder).trim_end_matches('\\'));
        let project = self
            .roots
            .iter()
            .find(|(_, root)| inside.starts_with(root.as_str()))
            .map_or_else(
                || {
                    folder
                        .components()
                        .filter_map(|component| match component {
                            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
                            _ => None,
                        })
                        .take_while(|part| !part.starts_with('.'))
                        .last()
                        .unwrap_or_else(|| "Zonder project".to_owned())
                },
                |(name, _)| name.clone(),
            );
        self.found.borrow_mut().insert(folder.to_path_buf(), project.clone());
        project
    }
}

/// A path in lower case with backslashes, to compare folders as Windows does.
fn comparable(path: &Path) -> String {
    path.to_string_lossy().to_lowercase().replace('/', "\\")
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
