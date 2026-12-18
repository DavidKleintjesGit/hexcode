use std::collections::BTreeMap;
use std::path::PathBuf;

use laravel::time::civil::Weekday;
use laravel::time::{SignedDuration, Timestamp, tz};
use serde::Serialize;

use crate::usage::policies::{
    UsageConfidenceEnum, UsageEstimateDecisionObject, UsagePaceDecisionObject, UsagePaceEnum,
};

/// One reading of Claude's usage screen, with the tokens counted on this computer at that moment.
#[derive(Clone)]
pub struct UsageMeasurementEntity {
    pub taken_at: Timestamp,
    pub week_percent: f64,
    pub week_resets_at: Timestamp,
    pub week_tokens: u64,
    pub five_hour_percent: f64,
    pub five_hour_resets_at: Timestamp,
    pub five_hour_tokens: u64,
}

pub struct UsageMeasurementEntityCollection(pub Vec<UsageMeasurementEntity>);

/// The limits Claude Code reported for this account: how much of each window is used and when it resets.
pub struct ClaudeRateLimitEntity {
    pub reported_at: Timestamp,
    pub week_percent: f64,
    pub week_resets_at: Timestamp,
    pub five_hour_percent: f64,
    pub five_hour_resets_at: Timestamp,
}

/// One answer Claude Code logged, with the tokens it took.
#[derive(Clone)]
pub struct TokenRecordEntity {
    pub at: Timestamp,
    pub model: String,
    /// The folder the session worked in.
    pub folder: PathBuf,
    pub branch: Option<String>,
    pub tokens: u64,
}

pub struct TokenRecordEntityCollection(pub Vec<TokenRecordEntity>);

impl TokenRecordEntityCollection {
    /// The tokens taken from `from` up to and including `until`.
    pub fn total_between(&self, from: Timestamp, until: Timestamp) -> u64 {
        self.0
            .iter()
            .filter(|record| record.at >= from && record.at <= until)
            .map(|record| record.tokens)
            .sum()
    }
}

/// One limit right now: its window, what it used, its estimated total and its pace.
pub struct UsageLimitEntity {
    pub name: &'static str,
    pub window_start: Timestamp,
    /// When the window resets; `None` when no measurement covers this window.
    pub window_end: Option<Timestamp>,
    pub used: u64,
    pub estimate: UsageEstimateDecisionObject,
    pub pace: UsagePaceDecisionObject,
}

/// A share of the week's tokens, by project, ticket or model.
pub struct UsageShareEntity {
    pub name: String,
    pub tokens: u64,
}

/// Everything the usage page shows.
pub struct UsageOverviewEntity {
    pub now: Timestamp,
    pub five_hour: UsageLimitEntity,
    pub week: UsageLimitEntity,
    pub measurement_count: usize,
    pub last_measured_at: Option<Timestamp>,
    /// Tokens per project in the week window, most first.
    pub projects: Vec<UsageShareEntity>,
    /// Tokens per ticket or own task in the week window, most first.
    pub tickets: Vec<UsageShareEntity>,
    /// Tokens per model in the week window, most first.
    pub models: Vec<UsageShareEntity>,
    /// Tokens per day of the week window, from its first day up to today.
    pub days: Vec<(Timestamp, u64)>,
    /// The project of each five-hour token, for the colours of the five-hour bar.
    pub five_hour_projects: Vec<UsageShareEntity>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageSegmentView {
    pub name: String,
    /// The width in the bar, as a percentage of the total.
    pub width: f64,
    pub tone: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageMeterView {
    pub name: &'static str,
    pub left_label: String,
    pub used_label: String,
    pub reset_label: String,
    /// The share in use, from 0 to 100; `None` without an estimated total.
    pub percent: Option<f64>,
    pub segments: Vec<UsageSegmentView>,
    /// Where the projection at the reset sits on the bar, from 0 to 100.
    pub projection: Option<f64>,
    pub pace_label: String,
    pub tone: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageShareView {
    pub name: String,
    pub tokens_label: String,
    pub share_label: String,
    pub tone: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageDayView {
    pub label: &'static str,
    pub tokens_label: String,
    /// The height of the bar, from 0 to 100.
    pub height: f64,
    pub over_pace: bool,
    pub today: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageEstimatePointView {
    pub label: String,
    /// The height in the chart, from 0 to 100.
    pub height: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageView {
    pub measured_label: String,
    pub confidence_label: &'static str,
    pub reliable: bool,
    pub five_hour: UsageMeterView,
    pub week: UsageMeterView,
    pub projects: Vec<UsageShareView>,
    pub tickets: Vec<UsageShareView>,
    pub models: Vec<UsageShareView>,
    pub days: Vec<UsageDayView>,
    /// The height of an even pace in the day chart, from 0 to 100; `None` without an estimated total.
    pub pace_height: Option<f64>,
    pub pace_label: String,
    pub estimates: Vec<UsageEstimatePointView>,
    /// The value of the form's week reset field, a week after the last known reset.
    pub week_resets_at_default: String,
}

/// The two meters in the sidebar.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageSummaryView {
    pub week_left_label: String,
    pub week_percent: Option<f64>,
    pub week_tone: &'static str,
    pub five_hour_left_label: String,
    pub five_hour_percent: Option<f64>,
    pub five_hour_tone: &'static str,
}

impl UsageOverviewEntity {
    pub fn to_view(&self) -> UsageView {
        let week_total = self.week.estimate.total;
        let share_base = week_total.unwrap_or(self.week.used).max(1);
        let pace_per_day = week_total.map(|total| total / 7);
        let tallest = self
            .days
            .iter()
            .map(|(_, tokens)| *tokens)
            .chain(pace_per_day)
            .max()
            .unwrap_or(0)
            .max(1);
        let today = local_date(self.now);
        let history = &self.week.estimate.history;
        let highest_estimate = history.iter().copied().max().unwrap_or(0).max(1);

        UsageView {
            measured_label: match self.last_measured_at {
                Some(last) => format!("{} metingen · laatst {}", self.measurement_count, clock_label(last)),
                None => "Nog geen meting".to_owned(),
            },
            confidence_label: self.week.estimate.confidence.label(),
            reliable: self.week.estimate.confidence == UsageConfidenceEnum::Reliable,
            five_hour: self.five_hour.to_view(&self.five_hour_projects, self.now),
            week: self.week.to_view(&self.projects, self.now),
            projects: shares(&self.projects, share_base),
            tickets: shares(&self.tickets, share_base).into_iter().take(5).collect(),
            models: shares(&self.models, self.week.used.max(1)),
            days: self
                .days
                .iter()
                .map(|(day, tokens)| UsageDayView {
                    label: weekday_label(day_weekday(*day)),
                    tokens_label: token_label(*tokens),
                    height: *tokens as f64 / tallest as f64 * 100.0,
                    over_pace: pace_per_day.is_some_and(|pace| *tokens > pace),
                    today: local_date(*day) == today,
                })
                .collect(),
            pace_height: pace_per_day.map(|pace| pace as f64 / tallest as f64 * 100.0),
            pace_label: pace_per_day.map_or_else(String::new, |pace| format!("{} per dag", token_label(pace))),
            estimates: history
                .iter()
                .map(|estimate| UsageEstimatePointView {
                    label: token_label(*estimate),
                    height: *estimate as f64 / highest_estimate as f64 * 100.0,
                })
                .collect(),
            week_resets_at_default: self
                .week
                .window_end
                .map(|end| {
                    let end = if end <= self.now {
                        end.checked_add(SignedDuration::from_hours(24 * 7)).unwrap_or(end)
                    } else {
                        end
                    };
                    end.to_zoned_datetime(tz::TimeZone::system())
                        .strftime("%Y-%m-%dT%H:%M")
                        .to_string()
                })
                .unwrap_or_default(),
        }
    }

    pub fn to_summary_view(&self) -> UsageSummaryView {
        UsageSummaryView {
            week_left_label: self.week.left_label(),
            week_percent: self.week.percent(),
            week_tone: self.week.pace.pace.tone(),
            five_hour_left_label: self.five_hour.left_label(),
            five_hour_percent: self.five_hour.percent(),
            five_hour_tone: self.five_hour.pace.pace.tone(),
        }
    }
}

impl UsageLimitEntity {
    fn percent(&self) -> Option<f64> {
        self.estimate
            .total
            .filter(|_| self.window_end.is_some())
            .map(|total| (self.used as f64 / total.max(1) as f64 * 100.0).min(100.0))
    }

    fn left_label(&self) -> String {
        match (self.estimate.total, self.window_end) {
            (Some(total), Some(_)) => format!("nog {}", token_label(total.saturating_sub(self.used))),
            _ => format!("{} gebruikt", token_label(self.used)),
        }
    }

    fn to_view(&self, projects: &[UsageShareEntity], now: Timestamp) -> UsageMeterView {
        let percent = self.percent();
        let base = self
            .estimate
            .total
            .filter(|_| self.window_end.is_some())
            .unwrap_or(self.used)
            .max(1);
        let used_label = match (self.estimate.total, percent) {
            (Some(total), Some(percent)) => format!(
                "{} van ≈ {} gebruikt · {}%",
                token_label(self.used),
                token_label(total),
                percent.round()
            ),
            (Some(_), _) => format!("gebruikt sinds de reset om {}", clock_label(self.window_start)),
            _ if self.name == "Week" => "gebruikt in de laatste 7 dagen".to_owned(),
            _ => "gebruikt in de laatste 5 uur".to_owned(),
        };
        let reset_label = match self.window_end {
            Some(end) => format!(
                "reset {} · over {}",
                moment_label(end, now),
                span_label(end.duration_since(now))
            ),
            None => "reset onbekend".to_owned(),
        };
        let pace_label = match self.pace.pace {
            UsagePaceEnum::Unknown => match self.estimate.total {
                None => "Vul je percentage in voor een schatting".to_owned(),
                Some(_) => "Geen meting voor dit venster".to_owned(),
            },
            UsagePaceEnum::Calm | UsagePaceEnum::Tight => format!(
                "{} · ±{}% bij reset",
                if self.pace.pace == UsagePaceEnum::Calm {
                    "Rustig"
                } else {
                    "Krap"
                },
                (self.pace.projected_share.unwrap_or(0.0) * 100.0).round()
            ),
            UsagePaceEnum::RunsOut => match (self.pace.runs_out_at, self.window_end) {
                (Some(runs_out_at), Some(end)) => format!(
                    "Op {}, {} vóór de reset",
                    moment_label(runs_out_at, now),
                    span_label(end.duration_since(runs_out_at))
                ),
                _ => "Op vóór de reset".to_owned(),
            },
        };
        UsageMeterView {
            name: self.name,
            left_label: match (self.estimate.total, self.window_end) {
                (Some(_), Some(_)) => self.left_label(),
                _ => token_label(self.used),
            },
            used_label,
            reset_label,
            percent,
            segments: projects
                .iter()
                .enumerate()
                .map(|(index, project)| UsageSegmentView {
                    name: format!("{} {}", project.name, token_label(project.tokens)),
                    width: project.tokens as f64 / base as f64 * 100.0,
                    tone: index.min(4),
                })
                .collect(),
            projection: self.pace.projected_share.map(|share| (share * 100.0).min(100.0)),
            pace_label,
            tone: self.pace.pace.tone(),
        }
    }
}

fn shares(shares: &[UsageShareEntity], base: u64) -> Vec<UsageShareView> {
    shares
        .iter()
        .enumerate()
        .map(|(index, share)| UsageShareView {
            name: share.name.clone(),
            tokens_label: token_label(share.tokens),
            share_label: format!("{}%", (share.tokens as f64 / base as f64 * 100.0).round()),
            tone: index.min(4),
        })
        .collect()
}

/// Tokens as people read them: `640 k`, `5,2 M`.
pub fn token_label(tokens: u64) -> String {
    if tokens >= 1_000_000_000 {
        format!("{:.1} mld", tokens as f64 / 1_000_000_000.0).replace('.', ",")
    } else if tokens >= 1_000_000 {
        format!("{:.1} M", tokens as f64 / 1_000_000.0).replace('.', ",")
    } else if tokens >= 1_000 {
        format!("{} k", tokens / 1_000)
    } else {
        tokens.to_string()
    }
}

fn local_date(moment: Timestamp) -> laravel::time::civil::Date {
    moment.to_zoned_datetime(tz::TimeZone::system()).date()
}

fn day_weekday(moment: Timestamp) -> Weekday {
    local_date(moment).weekday()
}

fn weekday_label(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Monday => "ma",
        Weekday::Tuesday => "di",
        Weekday::Wednesday => "wo",
        Weekday::Thursday => "do",
        Weekday::Friday => "vr",
        Weekday::Saturday => "za",
        Weekday::Sunday => "zo",
    }
}

fn clock_label(moment: Timestamp) -> String {
    moment
        .to_zoned_datetime(tz::TimeZone::system())
        .strftime("%H:%M")
        .to_string()
}

/// A moment as `18:20` today, or `do 17:00` on another day.
fn moment_label(moment: Timestamp, now: Timestamp) -> String {
    if local_date(moment) == local_date(now) {
        clock_label(moment)
    } else {
        format!("{} {}", weekday_label(day_weekday(moment)), clock_label(moment))
    }
}

/// A duration as `3 u 48 min` or `1 dag 2 u`.
fn span_label(duration: SignedDuration) -> String {
    let minutes = duration.as_mins().max(0);
    let (days, hours, minutes) = (minutes / 1_440, minutes / 60 % 24, minutes % 60);
    match (days, hours) {
        (0, 0) => format!("{minutes} min"),
        (0, _) => format!("{hours} u {minutes} min"),
        (1, _) => format!("1 dag {hours} u"),
        _ => format!("{days} dagen {hours} u"),
    }
}

/// The share of tokens per name, most first.
pub fn tally(entries: impl Iterator<Item = (String, u64)>) -> Vec<UsageShareEntity> {
    let mut totals: BTreeMap<String, u64> = BTreeMap::new();
    for (name, tokens) in entries {
        *totals.entry(name).or_default() += tokens;
    }
    let mut shares: Vec<_> = totals
        .into_iter()
        .filter(|(_, tokens)| *tokens > 0)
        .map(|(name, tokens)| UsageShareEntity { name, tokens })
        .collect();
    shares.sort_by_key(|share| std::cmp::Reverse(share.tokens));
    shares
}
