use std::collections::BTreeMap;
use std::path::PathBuf;

use laravel::time::civil::Weekday;
use laravel::time::{SignedDuration, Timestamp, tz};
use serde::Serialize;

use crate::session::entities::{SessionEntity, SessionTokenKindsEntity};
use crate::usage::policies::{
    TokenPriceFactsObject, TokenPricePolicy, UsageConfidenceEnum, UsageEstimateDecisionObject,
    UsageLimitChangeDecisionObject, UsageLimitChangeEnum, UsageMeasuringEnum, UsagePaceDecisionObject, UsagePaceEnum,
};

/// What usage is measured in: tokens as counted, or their weight by what they cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum UsageMeasureEnum {
    #[default]
    Count,
    Weight,
}

/// How an amount of usage is written: a share of the week's limit once Claude reported a percentage, else tokens
/// or dollars.
#[derive(Clone, Copy)]
pub struct UsageScaleView {
    pub measure: UsageMeasureEnum,
    /// A whole week's limit in the measure; `None` while Claude has not reported a percentage.
    pub week_budget: Option<u64>,
}

impl UsageScaleView {
    pub fn label(self, amount: u64) -> String {
        match (self.measure, self.week_budget) {
            (_, Some(budget)) => share_of_week_label(amount, budget),
            (UsageMeasureEnum::Count, None) => token_label(amount),
            (UsageMeasureEnum::Weight, None) => format!("$ {:.2}", amount as f64 / 1_000_000.0).replace('.', ","),
        }
    }

    /// What follows a label: the window it is a share of, or its unit.
    fn suffix(self) -> String {
        match self.week_budget {
            Some(_) => "van je week".to_owned(),
            None => "tokens".to_owned(),
        }
    }
}

/// An amount as a share of the week's limit: `3,4%`, or `< 0,1%` for a sliver.
pub fn share_of_week_label(amount: u64, budget: u64) -> String {
    let percent = amount as f64 / budget.max(1) as f64 * 100.0;
    if percent < 0.05 {
        "< 0,1%".to_owned()
    } else {
        format!("{percent:.1}%").replace('.', ",")
    }
}

/// One reading of Claude's usage screen, with the tokens counted on this computer at that moment.
#[derive(Clone)]
pub struct UsageMeasurementEntity {
    pub taken_at: Timestamp,
    pub week_percent: f64,
    pub week_resets_at: Timestamp,
    pub week_tokens: u64,
    /// The weight used in the week up to the measurement; `None` for a measurement stored without it.
    pub week_weight: Option<u64>,
    pub five_hour_percent: f64,
    pub five_hour_resets_at: Timestamp,
    pub five_hour_tokens: u64,
    pub five_hour_weight: Option<u64>,
    /// The step Claude gave the percentages in: 0.1 or 1.
    pub step: f64,
}

pub struct UsageMeasurementEntityCollection(pub Vec<UsageMeasurementEntity>);

/// Claude Code's sign-in on this computer.
pub struct ClaudeSignInEntity {
    /// Set when Claude Code marked the sign-in as ended and a new `/login` is needed.
    pub ended: bool,
}

/// The limits Claude reported for this account: how much of each window is used and when it resets.
#[derive(Clone)]
pub struct ClaudeRateLimitEntity {
    pub reported_at: Timestamp,
    pub week_percent: f64,
    pub week_resets_at: Timestamp,
    pub five_hour_percent: f64,
    pub five_hour_resets_at: Timestamp,
    /// The step the percentages are given in: 0.1 or 1.
    pub step: f64,
}

/// One answer Claude Code logged, with the tokens it took.
#[derive(Clone)]
pub struct TokenRecordEntity {
    pub at: Timestamp,
    pub model: String,
    /// The folder the session worked in.
    pub folder: PathBuf,
    /// The Claude Code session the answer belongs to; a sub-agent's answers carry the session that started it.
    pub session: Option<String>,
    pub branch: Option<String>,
    pub kinds: SessionTokenKindsEntity,
}

impl TokenRecordEntity {
    pub fn tokens(&self) -> u64 {
        self.kinds.total()
    }

    /// What the answer would cost on the Claude API, in millionths of a dollar.
    pub fn cost(&self) -> u64 {
        self.cost_as(&self.model)
    }

    /// What the answer would cost had `model` given it.
    pub fn cost_as(&self, model: &str) -> u64 {
        TokenPricePolicy
            .decide(TokenPriceFactsObject {
                model,
                kinds: self.kinds,
            })
            .cost
    }

    pub fn amount(&self, measure: UsageMeasureEnum) -> u64 {
        match measure {
            UsageMeasureEnum::Count => self.tokens(),
            UsageMeasureEnum::Weight => self.cost(),
        }
    }
}

pub struct TokenRecordEntityCollection(pub Vec<TokenRecordEntity>);

/// How one session started: the fixed base its first answer read and the MCP servers it had and used.
#[derive(Clone)]
pub struct SessionOpeningEntity {
    pub at: Timestamp,
    /// The Claude Code session it opened.
    pub session: Option<String>,
    pub folder: PathBuf,
    /// The context of the first answer.
    pub base: u64,
    /// Each MCP server the session had, with the characters of its instructions.
    pub servers: std::collections::BTreeMap<String, u64>,
    /// The MCP servers whose tools the session called, with how often.
    pub servers_used: std::collections::BTreeMap<String, usize>,
    /// The names connectors give themselves, by server.
    pub server_names: std::collections::BTreeMap<String, String>,
}

pub struct SessionOpeningEntityCollection(pub Vec<SessionOpeningEntity>);

impl TokenRecordEntityCollection {
    /// The usage from `from` up to and including `until`.
    pub fn total_between(&self, from: Timestamp, until: Timestamp, measure: UsageMeasureEnum) -> u64 {
        self.0
            .iter()
            .filter(|record| record.at >= from && record.at <= until)
            .map(|record| record.amount(measure))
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
    /// The share Claude last showed for this window, with the amount counted in it up to that moment.
    pub measured: Option<(f64, u64)>,
    pub estimate: UsageEstimateDecisionObject,
    pub pace: UsagePaceDecisionObject,
}

/// A share of the week's usage, by project, ticket or model.
#[derive(Clone)]
pub struct UsageShareEntity {
    pub name: String,
    pub tokens: u64,
    /// What the tokens would cost on the Claude API, in millionths of a dollar.
    pub cost: u64,
}

impl UsageShareEntity {
    pub fn amount(&self, measure: UsageMeasureEnum) -> u64 {
        match measure {
            UsageMeasureEnum::Count => self.tokens,
            UsageMeasureEnum::Weight => self.cost,
        }
    }
}

/// One finished week, from reset to reset, as it was stored.
pub struct UsageWeekEntity {
    pub start: Timestamp,
    pub end: Timestamp,
    pub tokens: u64,
    /// The share of the limit Claude last reported for this week; `None` when it was not measured.
    pub final_percent: Option<f64>,
    pub projects: Vec<UsageShareEntity>,
    pub tickets: Vec<UsageShareEntity>,
    pub models: Vec<UsageShareEntity>,
    pub busiest_start: Option<Timestamp>,
    pub busiest_tokens: u64,
    pub busiest_projects: Vec<UsageShareEntity>,
    /// The tokens used since the start, counted up every hour until the end.
    pub timeline: Vec<(Timestamp, u64)>,
    /// The tokens and cost of every kind; empty for a week read back from storage.
    pub kinds: Vec<TokenKindTotalEntity>,
}

pub struct UsageWeekEntityCollection(pub Vec<UsageWeekEntity>);

/// Everything the usage page shows.
/// A stretch dragged out on the usage chart, with the sessions that used tokens in it.
pub struct UsageRangeEntity {
    pub start: Timestamp,
    pub end: Timestamp,
    /// Each session with its tokens and their cost in the stretch, most costly first; `None` for a session
    /// Claude Desktop no longer shows.
    pub sessions: Vec<(Option<SessionEntity>, String, u64, u64)>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageRangeSessionView {
    /// The id to open the session's usage page with; `None` when it is no longer open.
    pub id: Option<String>,
    pub name: String,
    pub project: String,
    pub tokens_label: String,
    pub cost_share_label: String,
    /// The cost against the most costly session, from 0 to 100.
    pub width: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageRangeView {
    pub start: i64,
    pub end: i64,
    pub label: String,
    pub tokens_label: String,
    /// The cost as a share of the week's limit, as `3,4%`; empty while Claude has not reported a percentage.
    pub week_share_label: String,
    pub sessions: Vec<UsageRangeSessionView>,
}

impl UsageRangeEntity {
    pub fn to_view(&self, week_budget: Option<u64>) -> UsageRangeView {
        let tokens: u64 = self.sessions.iter().map(|(_, _, tokens, _)| tokens).sum();
        let cost: u64 = self.sessions.iter().map(|(_, _, _, cost)| cost).sum();
        let highest = self
            .sessions
            .iter()
            .map(|(_, _, _, cost)| *cost)
            .max()
            .unwrap_or(0)
            .max(1);
        UsageRangeView {
            start: self.start.as_second(),
            end: self.end.as_second(),
            label: if local_date(self.start) == local_date(self.end) {
                format!("{} – {}", clock_label(self.start), clock_label(self.end))
            } else {
                let day = |moment: Timestamp| {
                    format!(
                        "{} {} {}",
                        weekday_label(day_weekday(moment)),
                        local_date(moment).day(),
                        clock_label(moment)
                    )
                };
                format!("{} – {}", day(self.start), day(self.end))
            },
            tokens_label: token_label(tokens),
            week_share_label: week_budget.map_or_else(String::new, |budget| share_of_week_label(cost, budget)),
            sessions: self
                .sessions
                .iter()
                .map(
                    |(session, fallback, session_tokens, session_cost)| UsageRangeSessionView {
                        id: session.as_ref().map(|session| session.id.0.clone()),
                        name: session
                            .as_ref()
                            .map_or_else(|| fallback.clone(), |session| session.title.clone()),
                        project: session
                            .as_ref()
                            .and_then(|session| session.project.clone())
                            .unwrap_or_default(),
                        tokens_label: token_label(*session_tokens),
                        cost_share_label: share_label(*session_cost, cost),
                        width: *session_cost as f64 / highest as f64 * 100.0,
                    },
                )
                .collect(),
        }
    }
}

/// One local day from midnight to midnight, with its tokens counted up until now.
pub struct UsageDayEntity {
    pub start: Timestamp,
    pub end: Timestamp,
    pub timeline: Vec<(Timestamp, u64)>,
}

pub struct UsageOverviewEntity {
    pub now: Timestamp,
    pub measure: UsageMeasureEnum,
    pub five_hour_count: UsageLimitEntity,
    pub five_hour_weight: UsageLimitEntity,
    pub week_count: UsageLimitEntity,
    pub week_weight: UsageLimitEntity,
    /// How many tokens the weight left this week buys with each model family.
    pub reach: Vec<(String, u64)>,
    /// The tokens and cost of every kind in the week window.
    pub kinds: Vec<TokenKindTotalEntity>,
    pub measurement_count: usize,
    pub last_measured_at: Option<Timestamp>,
    /// Tokens per project in the week window, most first.
    pub projects: Vec<UsageShareEntity>,
    /// Tokens per ticket or own task in the week window, most first.
    pub tickets: Vec<UsageShareEntity>,
    /// Tokens per model in the week window, most first.
    pub models: Vec<UsageShareEntity>,
    /// The tokens used since the week reset, counted up every hour until now.
    pub timeline: Vec<(Timestamp, u64)>,
    /// The project of each five-hour token, for the colours of the five-hour bar.
    pub five_hour_projects: Vec<UsageShareEntity>,
    /// Today, counted up every quarter of an hour; empty when the day could not be placed.
    pub days: Vec<UsageDayEntity>,
    /// The finished weeks before the running one, newest first.
    pub weeks: Vec<UsageWeekEntity>,
    /// The index in `weeks` of the week to show; `None` shows the running week.
    pub chosen_week: Option<usize>,
    pub limit_history: UsageLimitHistoryEntity,
    pub measuring: UsageMeasuringEnum,
}

/// What Claude released for one window of a limit: the tokens counted up to the last measurement of that window,
/// divided by the share Claude reported then.
pub struct UsageReleaseEntity {
    pub start: Timestamp,
    pub current: bool,
    /// How many resets inside the window came before this limit: 0 for the limit the window opened with.
    pub after_reset: usize,
    /// `None` when no measurement of this window was high enough to count.
    pub tokens: Option<u64>,
    /// How far the release may be off, as a share of it, from the step Claude rounds its percentage to.
    pub margin: f64,
}

/// The released totals of the last weeks and five-hour windows, oldest first, with whether Claude changed them.
pub struct UsageLimitHistoryEntity {
    pub weeks: Vec<UsageReleaseEntity>,
    pub week_change: UsageLimitChangeDecisionObject,
    pub five_hours: Vec<UsageReleaseEntity>,
    pub five_hour_change: UsageLimitChangeDecisionObject,
}

impl UsageLimitHistoryEntity {
    pub fn to_view(&self) -> UsageLimitHistoryView {
        UsageLimitHistoryView {
            weeks: release_strip(
                &self.weeks,
                &self.week_change,
                |start| format!("wk {}", week_number(start)),
                |_| None,
            ),
            five_hours: release_strip(
                &self.five_hours,
                &self.five_hour_change,
                |start| {
                    start
                        .to_zoned_datetime(tz::TimeZone::system())
                        .strftime("%-Hu")
                        .to_string()
                },
                |start| Some(weekday_label(day_weekday(start)).to_owned()),
            ),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageLimitHistoryView {
    pub weeks: UsageReleaseStripView,
    pub five_hours: UsageReleaseStripView,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageReleaseStripView {
    pub change_label: String,
    pub change_tone: &'static str,
    /// The token levels of the scale beside the bars, from the bottom up.
    pub axis: Vec<UsageAxisTickView>,
    pub bars: Vec<UsageReleaseBarView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageAxisTickView {
    pub label: String,
    /// The height of the level, as a percentage of the bars' height.
    pub height: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageReleaseBarView {
    pub label: String,
    /// The day the window falls on, given on the first window of each day.
    pub day: Option<String>,
    /// `na reset` for a limit a reset gave inside the window, numbered from the second one.
    pub reset_label: Option<String>,
    pub current: bool,
    /// The tokens released; `None` when the window was not measured.
    pub released: Option<UsageReleaseValueView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageReleaseValueView {
    pub label: String,
    /// The height of the bar and the ends of its margin, as a percentage of the strip.
    pub height: f64,
    pub low: f64,
    pub high: f64,
}

/// The bars of one limit, each as high as the tokens released in its window.
fn release_strip(
    releases: &[UsageReleaseEntity],
    change: &UsageLimitChangeDecisionObject,
    label_of: impl Fn(Timestamp) -> String,
    day_of: impl Fn(Timestamp) -> Option<String>,
) -> UsageReleaseStripView {
    let top = releases
        .iter()
        .filter_map(|release| release.tokens.map(|tokens| tokens as f64 * (1.0 + release.margin)))
        .fold(1.0, f64::max);
    let value = |amount: Option<f64>, margin: f64| {
        amount.map(|amount| UsageReleaseValueView {
            label: token_label(amount.round() as u64),
            height: amount / top * 100.0,
            low: amount * (1.0 - margin) / top * 100.0,
            high: (amount * (1.0 + margin) / top * 100.0).min(100.0),
        })
    };
    let change_label = match (
        change.change,
        change.compared_with.and_then(|index| releases.get(index)),
    ) {
        (UsageLimitChangeEnum::Raised | UsageLimitChangeEnum::Lowered, Some(earlier)) => format!(
            "{} · ≈ {:+.0}% t.o.v. {}",
            change.change.label(),
            change.difference * 100.0,
            [day_of(earlier.start), Some(label_of(earlier.start))]
                .into_iter()
                .flatten()
                .collect::<Vec<String>>()
                .join(" ")
        ),
        _ => change.change.label().to_owned(),
    };
    // A round step of 1, 2 or 5 at a power of ten gives three to five levels up to the tallest bar.
    let rough_step = top / 4.0;
    let magnitude = 10f64.powf(rough_step.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|factor| factor * magnitude)
        .find(|candidate| *candidate >= rough_step)
        .unwrap_or(magnitude * 10.0);
    let axis = if top > 1.0 {
        (1..)
            .map(|index| step * index as f64)
            .take_while(|level| *level <= top)
            .map(|level| UsageAxisTickView {
                label: token_label(level.round() as u64).replace(",0 ", " "),
                height: level / top * 100.0,
            })
            .collect()
    } else {
        Vec::new()
    };
    UsageReleaseStripView {
        change_label,
        change_tone: change.change.tone(),
        axis,
        bars: releases
            .iter()
            .enumerate()
            .map(|(index, release)| UsageReleaseBarView {
                label: label_of(release.start),
                day: day_of(release.start).filter(|day| {
                    index == 0 || releases.get(index - 1).and_then(|before| day_of(before.start)).as_ref() != Some(day)
                }),
                reset_label: match release.after_reset {
                    0 => None,
                    1 => Some("na reset".to_owned()),
                    count => Some(format!("na reset {count}")),
                },
                current: release.current,
                released: value(release.tokens.map(|tokens| tokens as f64), release.margin),
            })
            .collect(),
    }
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
    /// What the share left is of, as `van je week`; empty when the left label holds no share.
    pub left_suffix: String,
    /// How many tokens the weight left buys per model family; `None` outside the running week.
    pub reach_label: Option<String>,
    pub used_label: String,
    pub reset_label: String,
    /// The share in use, from 0 to 100; `None` without an estimated total.
    pub percent: Option<f64>,
    pub segments: Vec<UsageSegmentView>,
    pub pace_label: String,
    pub tone: &'static str,
}

/// One line of a list: its tokens, and its share of what the list's tokens cost.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageShareView {
    pub name: String,
    pub tokens_label: String,
    pub cost_share_label: String,
    /// The cost against the most costly line, from 0 to 100.
    pub width: f64,
    pub tone: usize,
}

/// A place in the week chart: `x` from reset to reset and `y` from zero to the top, both from 0 to 100.
#[derive(Serialize, Clone, Copy)]
pub struct UsageChartPointView {
    pub x: f64,
    pub y: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageChartTickView {
    pub x: f64,
    pub label: String,
}

/// A moment in a usage chart: how far along the chart from 0 to 100, and the tokens counted up by then.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageChartTokensView {
    pub x: f64,
    pub tokens: u64,
}

/// An earlier week or day drawn on the same time axis, to compare with.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageCompareLineView {
    /// How many weeks or days back, as `w1` or `d1`; stays the same from one visit to the next.
    pub key: String,
    pub label: String,
    pub points: Vec<UsageChartTokensView>,
}

/// A week from reset to reset, or a day from midnight: the tokens used so far against an even pace up to the
/// limit, with earlier weeks or days to compare with.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageWeekChartView {
    pub title: String,
    /// The span as unix seconds, to turn a dragged-out part back into moments.
    pub start: i64,
    pub end: i64,
    pub used: Vec<UsageChartTokensView>,
    pub now: UsageChartTokensView,
    pub now_label: String,
    /// The limit of this span; `None` without an estimated total.
    pub limit: Option<u64>,
    pub limit_label: String,
    /// Where today's pace ends at the end of the span; `None` without an estimated total.
    pub projection: Option<UsageChartTokensView>,
    pub projection_label: String,
    pub projection_over: bool,
    /// How far the use so far is above or below an even pace.
    pub pace_label: String,
    pub ahead: bool,
    pub ticks: Vec<UsageChartTickView>,
    pub compare: Vec<UsageCompareLineView>,
    /// The weight of a whole week, to write the axis as shares of it; `None` when the axis counts tokens.
    pub axis_budget: Option<u64>,
    /// Where a reset taken inside the span lies, from 0 to 100; the use is counted again from there.
    pub reset_x: Option<f64>,
}

/// One week in the strip of weeks above the usage page.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageWeekBarView {
    pub weeks_back: usize,
    pub label: String,
    pub tokens_label: String,
    /// The height of the bar, from 0 to 100.
    pub height: f64,
    pub chosen: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageView {
    pub week_label: String,
    pub older: Option<usize>,
    pub newer: Option<usize>,
    pub strip: Vec<UsageWeekBarView>,
    pub past: bool,
    pub measured_label: String,
    /// Why Hexcode does not measure Claude's limits; empty while it does.
    pub measuring_warning: &'static str,
    pub confidence_label: &'static str,
    pub reliable: bool,
    pub five_hour: UsageMeterView,
    pub week: UsageMeterView,
    pub projects: Vec<UsageShareView>,
    pub tickets: Vec<UsageShareView>,
    pub models: Vec<UsageShareView>,
    pub week_chart: UsageWeekChartView,
    /// Today from midnight; `None` for a finished week.
    pub day_chart: Option<UsageWeekChartView>,
    pub kinds: TokenKindsView,
    pub factors: TokenFactorTableView,
    /// What Claude released in the last weeks and five-hour windows; `None` for a finished week.
    pub limit_history: Option<UsageLimitHistoryView>,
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
    /// The week limit in the chosen measure.
    pub fn week(&self) -> &UsageLimitEntity {
        match self.measure {
            UsageMeasureEnum::Count => &self.week_count,
            UsageMeasureEnum::Weight => &self.week_weight,
        }
    }

    /// The five-hour limit in the chosen measure.
    pub fn five_hour(&self) -> &UsageLimitEntity {
        match self.measure {
            UsageMeasureEnum::Count => &self.five_hour_count,
            UsageMeasureEnum::Weight => &self.five_hour_weight,
        }
    }

    pub fn scale(&self) -> UsageScaleView {
        UsageScaleView {
            measure: self.measure,
            week_budget: self.week().estimate.total,
        }
    }

    pub fn to_view(&self) -> UsageView {
        let scale = self.scale();
        let chosen = self.chosen_week.map(|index| index + 1).unwrap_or(0);
        let strip_weeks: Vec<(usize, Timestamp, u64)> = self
            .weeks
            .iter()
            .enumerate()
            .take(7)
            .map(|(index, week)| (index + 1, week.start, week.tokens))
            .rev()
            .chain(std::iter::once((
                0,
                self.week()
                    .window_end
                    .and_then(|end| end.checked_sub(SignedDuration::from_hours(24 * 7)).ok())
                    .unwrap_or(self.week().window_start),
                self.timeline.last().map_or(self.week().used, |(_, tokens)| *tokens),
            )))
            .collect();
        let highest = strip_weeks
            .iter()
            .map(|(_, _, tokens)| *tokens)
            .max()
            .unwrap_or(0)
            .max(1);
        let strip = strip_weeks
            .iter()
            .map(|(weeks_back, start, tokens)| UsageWeekBarView {
                weeks_back: *weeks_back,
                label: format!("wk {}", week_number(*start)),
                tokens_label: scale.label(*tokens),
                height: (*tokens as f64 / highest as f64 * 100.0).max(4.0),
                chosen: *weeks_back == chosen,
            })
            .collect();
        let older = (chosen < self.weeks.len()).then_some(chosen + 1);
        let newer = chosen.checked_sub(1);

        if let Some(index) = self.chosen_week {
            let week = &self.weeks[index];
            let earlier = self.weeks.get(index + 1..).unwrap_or_default();
            return UsageView {
                week_label: week_label(week.start, week.end),
                older,
                newer,
                strip,
                past: true,
                ..self.past_view(week, earlier)
            };
        }

        let week_total = self.week().estimate.total;
        let end = self.week().window_end.unwrap_or_else(|| {
            self.week()
                .window_start
                .checked_add(SignedDuration::from_hours(24 * 7))
                .unwrap_or(self.now)
        });
        let total = week_total.filter(|_| self.week().window_end.is_some());
        let week_start = end.checked_sub(SignedDuration::from_hours(24 * 7)).unwrap_or(end);
        let week_cost: u64 = self.models.iter().map(|model| model.cost).sum();
        UsageView {
            week_label: week_label(week_start, end),
            older,
            newer,
            strip,
            past: false,
            measured_label: match self.last_measured_at {
                Some(last) if local_date(last) == local_date(self.now) => {
                    format!("{} metingen · laatst {}", self.measurement_count, clock_label(last))
                }
                Some(last) => format!(
                    "{} metingen · laatst {} {} · daarna geschat uit tokens",
                    self.measurement_count,
                    weekday_label(day_weekday(last)),
                    clock_label(last)
                ),
                None => "Nog geen meting".to_owned(),
            },
            measuring_warning: self.measuring.label(),
            confidence_label: self.week().estimate.confidence.label(),
            reliable: self.week().estimate.confidence == UsageConfidenceEnum::Reliable,
            five_hour: self.meter(&self.five_hour_count, &self.five_hour_weight, &self.five_hour_projects),
            week: UsageMeterView {
                reach_label: self.reach_label(),
                ..self.meter(&self.week_count, &self.week_weight, &self.projects)
            },
            projects: shares(&self.projects, week_cost),
            tickets: shares(&self.tickets, week_cost).into_iter().take(5).collect(),
            models: shares(&self.models, week_cost),
            kinds: token_kinds_view(&self.kinds),
            factors: token_factor_table(),
            week_chart: usage_chart(ChartFacts {
                scale,
                title: "Deze week".to_owned(),
                start: week_start,
                end,
                counted_from: self.week().window_start,
                timeline: &self.timeline,
                used: self.week().used,
                at: self.now,
                at_label: format!("nu {}", scale.label(self.week().used)),
                total,
                projected: total
                    .zip(self.week().pace.projected_share)
                    .map(|(total, share)| (share * total as f64) as u64),
                end_label: "bij de reset",
                ticks: day_ticks(week_start, end),
                compare: with_average(week_lines(&self.weeks, end.duration_since(week_start))),
            }),
            day_chart: self.day_chart(total),
            limit_history: Some(self.limit_history.to_view()),
        }
    }

    /// Today from midnight against a seventh of the week's limit, with the days before it to compare with.
    fn day_chart(&self, week_total: Option<u64>) -> Option<UsageWeekChartView> {
        let scale = self.scale();
        let today = self.days.first()?;
        let used = today.timeline.last().map_or(0, |(_, tokens)| *tokens);
        let span = today.end.duration_since(today.start);
        let elapsed = self.now.duration_since(today.start);
        let total = week_total.map(|total| total / 7);
        let projected = (total.is_some() && elapsed >= SignedDuration::from_hours(1))
            .then(|| (used as f64 * span.as_secs_f64() / elapsed.as_secs_f64()) as u64);
        Some(usage_chart(ChartFacts {
            scale,
            title: "Vandaag".to_owned(),
            start: today.start,
            end: today.end,
            counted_from: today.start,
            timeline: &today.timeline,
            used,
            at: self.now,
            at_label: format!("nu {}", scale.label(used)),
            total,
            projected,
            end_label: "om middernacht",
            ticks: (1..8)
                .map(|part| UsageChartTickView {
                    x: part as f64 / 8.0 * 100.0,
                    label: format!("{:02}:00", part * 3),
                })
                .collect(),
            compare: with_average(same_weekdays(today.start, span, &self.weeks)),
        }))
    }

    fn past_view(&self, week: &UsageWeekEntity, earlier: &[UsageWeekEntity]) -> UsageView {
        let scale = self.scale();
        let previous = earlier.first();
        let total = week
            .final_percent
            .filter(|percent| *percent > 0.0)
            .map(|percent| (week.tokens as f64 / (percent / 100.0)) as u64);
        let share_base = total.unwrap_or(week.tokens).max(1);
        let week_cost: u64 = week.projects.iter().map(|project| project.cost).sum();
        let delta_label = previous
            .filter(|previous| previous.tokens > 0)
            .map_or_else(String::new, |previous| {
                let change = (week.tokens as f64 / previous.tokens as f64 - 1.0) * 100.0;
                format!(
                    " · {}{}% t.o.v. wk {}",
                    if change >= 0.0 { "+" } else { "−" },
                    change.abs().round(),
                    week_number(previous.start)
                )
            });
        let segments = |projects: &[UsageShareEntity], base: u64| -> Vec<UsageSegmentView> {
            projects
                .iter()
                .enumerate()
                .map(|(index, project)| UsageSegmentView {
                    name: format!("{} {}", project.name, scale.label(project.amount(scale.measure))),
                    width: project.amount(scale.measure) as f64 / base.max(1) as f64 * 100.0,
                    tone: index.min(4),
                })
                .collect()
        };
        let busiest_end = week
            .busiest_start
            .and_then(|start| start.checked_add(SignedDuration::from_hours(5)).ok());
        UsageView {
            week_label: String::new(),
            older: None,
            newer: None,
            strip: Vec::new(),
            past: true,
            measured_label: if week.final_percent.is_some() {
                "Gemeten door Claude, opgeslagen na de reset".to_owned()
            } else {
                "Teruggerekend uit de logboeken".to_owned()
            },
            measuring_warning: "",
            confidence_label: "",
            reliable: false,
            five_hour: UsageMeterView {
                name: "Drukste 5 uur",
                left_label: scale.label(week.busiest_tokens),
                used_label: match (week.busiest_start, busiest_end) {
                    (Some(start), Some(end)) => format!(
                        "{} {}–{}",
                        weekday_label(day_weekday(start)),
                        clock_label(start),
                        clock_label(end)
                    ),
                    _ => String::new(),
                },
                reset_label: String::new(),
                percent: None,
                segments: segments(&week.busiest_projects, week.busiest_tokens),
                left_suffix: scale.suffix(),
                reach_label: None,
                pace_label: format!(
                    "{}% van deze week",
                    (week.busiest_tokens as f64 / week.tokens.max(1) as f64 * 100.0).round()
                ),
                tone: "quiet",
            },
            week: UsageMeterView {
                name: "Week",
                left_label: scale.label(week.tokens),
                used_label: match week.final_percent {
                    Some(percent) => format!("Eindigde op {}% van de limiet{delta_label}", percent.round()),
                    None => format!("Limiet niet gemeten{delta_label}"),
                },
                reset_label: week_label(week.start, week.end),
                percent: week.final_percent.map(|percent| percent.min(100.0)),
                left_suffix: scale.suffix(),
                reach_label: None,
                segments: segments(&week.projects, share_base),
                pace_label: match week.final_percent {
                    Some(percent) if percent >= 90.0 => "Bijna op".to_owned(),
                    Some(_) => "Ruim binnen de limiet".to_owned(),
                    None => String::new(),
                },
                tone: match week.final_percent {
                    Some(percent) if percent >= 90.0 => "gold",
                    Some(_) => "green",
                    None => "quiet",
                },
            },
            projects: shares(&week.projects, week_cost),
            tickets: shares(&week.tickets, week_cost).into_iter().take(5).collect(),
            models: shares(&week.models, week_cost),
            kinds: token_kinds_view(&week.kinds),
            factors: token_factor_table(),
            limit_history: None,
            week_chart: usage_chart(ChartFacts {
                scale,
                title: format!("Week {}", week_number(week.start)),
                start: week.start,
                end: week.end,
                counted_from: week.start,
                timeline: &week.timeline,
                used: week.tokens,
                at: week.end,
                at_label: scale.label(week.tokens),
                total,
                projected: None,
                end_label: "bij de reset",
                ticks: day_ticks(week.start, week.end),
                compare: with_average(week_lines(earlier, week.end.duration_since(week.start))),
            }),
            day_chart: None,
        }
    }

    /// One meter: the share left of the limit, read off the estimate in counted tokens, which follows Claude's
    /// percentage more closely than the weight by API prices, with the tokens left at this week's way of working.
    fn meter(
        &self,
        count: &UsageLimitEntity,
        weight: &UsageLimitEntity,
        projects: &[UsageShareEntity],
    ) -> UsageMeterView {
        let chosen = match self.measure {
            UsageMeasureEnum::Count => count,
            UsageMeasureEnum::Weight => weight,
        };
        let view = chosen.to_view(projects, self.now, self.scale());
        let Some(percent) = count.percent().or_else(|| weight.percent()) else {
            return view;
        };
        let window = if count.name == "Week" {
            "van je week"
        } else {
            "van je 5 uur"
        };
        UsageMeterView {
            left_label: format!("nog {}%", (100.0 - percent).max(0.0).round()),
            left_suffix: window.to_owned(),
            used_label: match count.estimate.total {
                Some(total) => format!(
                    "≈ {} tokens per {} · nog ≈ {} bij je huidige manier van werken · uit {} punten in {} {}",
                    token_label(total),
                    if count.name == "Week" { "week" } else { "5 uur" },
                    token_label(total.saturating_sub(count.share_used())),
                    count.estimate.points.round(),
                    count.estimate.limits,
                    if count.estimate.limits == 1 {
                        "limiet"
                    } else {
                        "limieten"
                    }
                ),
                None => view.used_label.clone(),
            },
            percent: Some(percent),
            ..view
        }
    }

    fn reach_label(&self) -> Option<String> {
        (!self.reach.is_empty()).then(|| {
            let parts: Vec<String> = self
                .reach
                .iter()
                .map(|(family, tokens)| format!("{family} ≈ {}", token_label(*tokens)))
                .collect();
            format!("Met wat je over hebt: {} tokens", parts.join(" · "))
        })
    }

    pub fn to_summary_view(&self) -> UsageSummaryView {
        UsageSummaryView {
            week_left_label: self.week().left_label(),
            week_percent: self.week().percent(),
            week_tone: self.week().pace.pace.tone(),
            five_hour_left_label: self.five_hour().left_label(),
            five_hour_percent: self.five_hour().percent(),
            five_hour_tone: self.five_hour().pace.pace.tone(),
        }
    }
}

impl UsageLimitEntity {
    /// How much of the total is in use: the share Claude last showed, plus what was counted since, else all that
    /// was counted.
    pub fn used_by_share(used: u64, measured: Option<(f64, u64)>, total: Option<u64>) -> u64 {
        match (measured, total) {
            (Some((percent, used_then)), Some(total)) => {
                (percent / 100.0 * total as f64).round() as u64 + used.saturating_sub(used_then)
            }
            _ => used,
        }
    }

    fn share_used(&self) -> u64 {
        Self::used_by_share(self.used, self.measured, self.estimate.total)
    }

    fn percent(&self) -> Option<f64> {
        self.estimate
            .total
            .filter(|_| self.window_end.is_some())
            .map(|total| (self.share_used() as f64 / total.max(1) as f64 * 100.0).min(100.0))
    }

    fn left_label(&self) -> String {
        match (self.estimate.total, self.window_end) {
            (Some(total), Some(_)) => format!("nog {}", token_label(total.saturating_sub(self.share_used()))),
            _ => format!("{} gebruikt", token_label(self.used)),
        }
    }

    fn to_view(&self, projects: &[UsageShareEntity], now: Timestamp, scale: UsageScaleView) -> UsageMeterView {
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
                scale.label(self.used),
                scale.label(total),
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
                None => "Nog geen meting van Claude".to_owned(),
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
                (Some(_), Some(_)) => format!(
                    "nog {}",
                    scale.label(self.estimate.total.unwrap_or(0).saturating_sub(self.used))
                ),
                _ => scale.label(self.used),
            },
            used_label,
            reset_label,
            percent,
            segments: projects
                .iter()
                .enumerate()
                .map(|(index, project)| UsageSegmentView {
                    name: format!("{} {}", project.name, scale.label(project.amount(scale.measure))),
                    width: project.amount(scale.measure) as f64 / base as f64 * 100.0,
                    tone: index.min(4),
                })
                .collect(),
            left_suffix: scale.suffix(),
            reach_label: None,
            pace_label,
            tone: self.pace.pace.tone(),
        }
    }
}

/// What the week chart is drawn from.
struct ChartFacts<'a> {
    scale: UsageScaleView,
    title: String,
    start: Timestamp,
    end: Timestamp,
    /// The moment the use counts from: `start`, or a reset taken inside the span.
    counted_from: Timestamp,
    timeline: &'a [(Timestamp, u64)],
    used: u64,
    /// The moment the use is shown at: now in a running span, its end in a finished one.
    at: Timestamp,
    at_label: String,
    total: Option<u64>,
    projected: Option<u64>,
    /// Where the projection ends, as `bij de reset`.
    end_label: &'static str,
    ticks: Vec<UsageChartTickView>,
    compare: Vec<UsageCompareLineView>,
}

fn usage_chart(facts: ChartFacts<'_>) -> UsageWeekChartView {
    let span = facts.end.duration_since(facts.start);
    let now_x = line_x(facts.start, span, facts.at);
    let reset_x = (facts.counted_from > facts.start).then(|| line_x(facts.start, span, facts.counted_from));
    let counted_x = reset_x.unwrap_or(0.0);
    let even_at = facts
        .total
        .map(|total| (total as f64 * (now_x - counted_x) / (100.0 - counted_x).max(f64::EPSILON)) as u64);
    let before_reset = facts
        .timeline
        .iter()
        .take_while(|(moment, _)| *moment < facts.counted_from)
        .last()
        .map_or(0, |(_, tokens)| *tokens);
    // The line keeps the use before a reset and drops to zero at it, as Claude starts counting again there.
    let before: Vec<(Timestamp, u64)> = facts
        .timeline
        .iter()
        .filter(|(moment, _)| *moment < facts.counted_from)
        .copied()
        .chain(
            reset_x
                .is_some()
                .then_some([(facts.counted_from, before_reset), (facts.counted_from, 0)])
                .into_iter()
                .flatten(),
        )
        .collect();
    let counted: Vec<(Timestamp, u64)> = before
        .into_iter()
        .chain(
            facts
                .timeline
                .iter()
                .filter(|(moment, _)| *moment >= facts.counted_from)
                .map(|(moment, tokens)| (*moment, tokens.saturating_sub(before_reset))),
        )
        .collect();
    UsageWeekChartView {
        title: facts.title,
        start: facts.start.as_second(),
        end: facts.end.as_second(),
        used: line_points(facts.start, span, &counted),
        now: UsageChartTokensView {
            x: now_x,
            tokens: facts.used,
        },
        now_label: facts.at_label,
        limit: facts.total,
        limit_label: facts
            .total
            .map_or_else(String::new, |total| format!("limiet ≈ {}", facts.scale.label(total))),
        projection: facts.projected.map(|projected| UsageChartTokensView {
            x: 100.0,
            tokens: projected,
        }),
        projection_label: facts.projected.map_or_else(String::new, |projected| {
            format!("Bij dit tempo ≈ {} {}", facts.scale.label(projected), facts.end_label)
        }),
        projection_over: matches!((facts.projected, facts.total), (Some(projected), Some(total)) if projected > total),
        pace_label: match (even_at, facts.projected) {
            (Some(even), Some(_)) if facts.used > even => {
                format!("{} boven gelijkmatig tempo", facts.scale.label(facts.used - even))
            }
            (Some(even), Some(_)) => format!("{} onder gelijkmatig tempo", facts.scale.label(even - facts.used)),
            _ => String::new(),
        },
        ahead: even_at.is_some_and(|even| facts.used > even),
        ticks: facts.ticks,
        compare: facts.compare,
        axis_budget: facts.scale.week_budget,
        reset_x,
    }
}

/// How far `moment` is along a span from `start`, from 0 to 100.
fn line_x(start: Timestamp, span: SignedDuration, moment: Timestamp) -> f64 {
    (moment.duration_since(start).as_secs_f64() / span.as_secs_f64().max(1.0) * 100.0).clamp(0.0, 100.0)
}

fn line_points(start: Timestamp, span: SignedDuration, timeline: &[(Timestamp, u64)]) -> Vec<UsageChartTokensView> {
    timeline
        .iter()
        .map(|(moment, tokens)| UsageChartTokensView {
            x: line_x(start, span, *moment),
            tokens: *tokens,
        })
        .collect()
}

/// The earlier weeks as lines on a week's time axis, newest first.
fn week_lines(earlier: &[UsageWeekEntity], span: SignedDuration) -> Vec<UsageCompareLineView> {
    earlier
        .iter()
        .enumerate()
        .map(|(index, week)| UsageCompareLineView {
            key: format!("w{}", index + 1),
            label: format!("Wk {}", week_number(week.start)),
            points: line_points(week.start, span, &week.timeline),
        })
        .collect()
}

/// The same weekday as the day starting at `today_start` in each earlier week, newest first, cut from the
/// hourly timelines of the stored weeks.
fn same_weekdays(today_start: Timestamp, span: SignedDuration, weeks: &[UsageWeekEntity]) -> Vec<UsageCompareLineView> {
    let zone = tz::TimeZone::system();
    let mut lines = Vec::new();
    let mut date = local_date(today_start);
    for back in 1..=weeks.len() {
        for _ in 0..7 {
            match date.yesterday() {
                Ok(earlier) => date = earlier,
                Err(_) => return lines,
            }
        }
        let bounds = date.to_zoned_datetime(zone.clone()).ok().zip(
            date.tomorrow()
                .ok()
                .and_then(|next| next.to_zoned_datetime(zone.clone()).ok()),
        );
        let Some((start, end)) = bounds.map(|(start, end)| (start.timestamp(), end.timestamp())) else {
            continue;
        };
        let Some(week) = weeks.iter().find(|week| week.start <= start && week.end >= end) else {
            continue;
        };
        let day: Vec<&(Timestamp, u64)> = week
            .timeline
            .iter()
            .filter(|(moment, _)| *moment >= start && *moment <= end)
            .collect();
        let base = day.first().map_or(0, |(_, tokens)| *tokens);
        lines.push(UsageCompareLineView {
            key: format!("d{back}"),
            label: format!("{} {}", weekday_label(date.weekday()), date.day()),
            points: day
                .iter()
                .map(|(moment, tokens)| UsageChartTokensView {
                    x: line_x(start, span, *moment),
                    tokens: tokens.saturating_sub(base),
                })
                .collect(),
        });
    }
    lines
}

/// Puts the average of the lines in front of them, point by point over the points they all have.
fn with_average(lines: Vec<UsageCompareLineView>) -> Vec<UsageCompareLineView> {
    let shortest = lines.iter().map(|line| line.points.len()).min().unwrap_or(0);
    if lines.len() < 2 || shortest == 0 {
        return lines;
    }
    let average = UsageCompareLineView {
        key: "avg".to_owned(),
        label: "Gemiddelde".to_owned(),
        points: (0..shortest)
            .map(|index| UsageChartTokensView {
                x: lines[0].points[index].x,
                tokens: lines.iter().map(|line| line.points[index].tokens).sum::<u64>() / lines.len() as u64,
            })
            .collect(),
    };
    std::iter::once(average).chain(lines).collect()
}

/// A tick at every local midnight inside a span, labelled with the day that starts there.
fn day_ticks(start: Timestamp, end: Timestamp) -> Vec<UsageChartTickView> {
    let span = end.duration_since(start);
    let zone = tz::TimeZone::system();
    let mut ticks = Vec::new();
    let mut day = local_date(start);
    while let Ok(next) = day.tomorrow() {
        day = next;
        let Ok(midnight) = day.to_zoned_datetime(zone.clone()) else {
            break;
        };
        let midnight = midnight.timestamp();
        if midnight >= end {
            break;
        }
        ticks.push(UsageChartTickView {
            x: line_x(start, span, midnight),
            label: weekday_label(day.weekday()).to_owned(),
        });
    }
    ticks
}

/// The ISO week number of the day a week starts on.
fn week_number(start: Timestamp) -> i8 {
    local_date(start).iso_week_date().week()
}

/// A week as `Week 51 · 17–24 dec`, or `Week 1 · 31 dec – 7 jan` across months.
fn week_label(start: Timestamp, end: Timestamp) -> String {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mrt", "apr", "mei", "jun", "jul", "aug", "sep", "okt", "nov", "dec",
    ];
    let (first, last) = (local_date(start), local_date(end));
    let month = |date: laravel::time::civil::Date| MONTHS[(date.month() - 1) as usize];
    let range = if first.month() == last.month() {
        format!("{}–{} {}", first.day(), last.day(), month(last))
    } else {
        format!("{} {} – {} {}", first.day(), month(first), last.day(), month(last))
    };
    format!("Week {} · {range}", week_number(start))
}

/// The lines of a list, each with its share of `cost_total`.
fn shares(shares: &[UsageShareEntity], cost_total: u64) -> Vec<UsageShareView> {
    let highest = shares.iter().map(|share| share.cost).max().unwrap_or(0).max(1);
    shares
        .iter()
        .enumerate()
        .map(|(index, share)| UsageShareView {
            name: share.name.clone(),
            tokens_label: token_label(share.tokens),
            cost_share_label: share_label(share.cost, cost_total),
            width: share.cost as f64 / highest as f64 * 100.0,
            tone: index.min(4),
        })
        .collect()
}

/// A part of a whole as people read it: `< 1%`, `4,5%`, `34%`.
pub fn share_label(part: u64, whole: u64) -> String {
    let percent = part as f64 / whole.max(1) as f64 * 100.0;
    if percent > 0.0 && percent < 1.0 {
        "< 1%".to_owned()
    } else if percent < 10.0 {
        format!("{percent:.1}%").replace('.', ",")
    } else {
        format!("{}%", percent.round())
    }
}

/// A kind of token Claude Code logs, in the order the pages show them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKindEnum {
    CacheRead,
    Input,
    CacheWrite5m,
    CacheWrite1h,
    Output,
}

impl TokenKindEnum {
    pub const ALL: [Self; 5] = [
        Self::CacheRead,
        Self::Input,
        Self::CacheWrite5m,
        Self::CacheWrite1h,
        Self::Output,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::CacheRead => "Cache gelezen",
            Self::Input => "Nieuwe invoer",
            Self::CacheWrite5m => "Cache · 5 min",
            Self::CacheWrite1h => "Cache · 1 uur",
            Self::Output => "Antwoorden",
        }
    }

    /// The tokens of this kind in `kinds`, as an answer of only this kind.
    pub fn only(self, kinds: SessionTokenKindsEntity) -> SessionTokenKindsEntity {
        let none = SessionTokenKindsEntity::default();
        match self {
            Self::CacheRead => SessionTokenKindsEntity {
                cache_read: kinds.cache_read,
                ..none
            },
            Self::Input => SessionTokenKindsEntity {
                input: kinds.input,
                ..none
            },
            Self::CacheWrite5m => SessionTokenKindsEntity {
                cache_write: kinds.cache_write.saturating_sub(kinds.cache_write_1h),
                ..none
            },
            Self::CacheWrite1h => SessionTokenKindsEntity {
                cache_write: kinds.cache_write_1h,
                cache_write_1h: kinds.cache_write_1h,
                ..none
            },
            Self::Output => SessionTokenKindsEntity {
                output: kinds.output,
                ..none
            },
        }
    }
}

/// The tokens of one kind over a set of answers, and what they would cost on the Claude API.
#[derive(Clone, Copy)]
pub struct TokenKindTotalEntity {
    pub kind: TokenKindEnum,
    pub tokens: u64,
    /// In millionths of a dollar.
    pub cost: u64,
}

/// Adds up the tokens and cost of every kind over answers, each given by its model.
pub fn kind_totals<'a>(answers: impl Iterator<Item = (&'a str, SessionTokenKindsEntity)>) -> Vec<TokenKindTotalEntity> {
    let mut per_model: BTreeMap<&str, SessionTokenKindsEntity> = BTreeMap::new();
    for (model, kinds) in answers {
        per_model.entry(model).or_default().add(kinds);
    }
    TokenKindEnum::ALL
        .into_iter()
        .map(|kind| {
            let (tokens, cost) = per_model.iter().fold((0, 0), |(tokens, cost), (model, kinds)| {
                let part = kind.only(*kinds);
                (
                    tokens + part.total(),
                    cost + TokenPricePolicy
                        .decide(TokenPriceFactsObject { model, kinds: part })
                        .cost,
                )
            });
            TokenKindTotalEntity { kind, tokens, cost }
        })
        .filter(|total| total.tokens > 0)
        .collect()
}

/// What one token of `kind` costs when `model` gives it, in millionths of a dollar.
fn cost_per_token(model: &str, kind: TokenKindEnum) -> f64 {
    // A million of every kind: of the two million cache writes, one million is kept for an hour.
    let million = SessionTokenKindsEntity {
        input: 1_000_000,
        output: 1_000_000,
        cache_write: 2_000_000,
        cache_write_1h: 1_000_000,
        cache_read: 1_000_000,
    };
    TokenPricePolicy
        .decide(TokenPriceFactsObject {
            model,
            kinds: kind.only(million),
        })
        .cost as f64
        / 1_000_000.0
}

/// One new input token of Sonnet, the unit every factor on the pages is written in, in millionths of a dollar.
fn unit_cost() -> f64 {
    cost_per_token("claude-sonnet-5-5", TokenKindEnum::Input)
}

/// A factor as people read it: `× 0,05`, `× 1,52`, `× 10`.
fn factor_label(factor: f64) -> String {
    let digits = if factor < 0.01 { 3 } else { 2 };
    let written = format!("{factor:.digits$}");
    let written = if written.contains('.') {
        written.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        written
    };
    format!("× {}", written.replace('.', ","))
}

/// One kind of token: its share of the tokens beside its share of the cost, and what one token counts as.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenKindRowView {
    pub label: &'static str,
    pub tone: usize,
    pub tokens_label: String,
    pub token_share_label: String,
    pub factor_label: String,
    pub cost_share_label: String,
    /// The share of the tokens and of the cost, from 0 to 100.
    pub token_width: f64,
    pub cost_width: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenKindsView {
    pub tokens_label: String,
    pub rows: Vec<TokenKindRowView>,
}

/// The kinds of token over a set of answers, as two bars of shares and a row per kind.
pub fn token_kinds_view(totals: &[TokenKindTotalEntity]) -> TokenKindsView {
    let tokens: u64 = totals.iter().map(|total| total.tokens).sum();
    let cost: u64 = totals.iter().map(|total| total.cost).sum();
    let unit = unit_cost();
    TokenKindsView {
        tokens_label: token_label(tokens),
        rows: totals
            .iter()
            .map(|total| {
                let per_token = total.cost as f64 / total.tokens.max(1) as f64;
                TokenKindRowView {
                    label: total.kind.label(),
                    tone: TokenKindEnum::ALL
                        .iter()
                        .position(|kind| *kind == total.kind)
                        .unwrap_or(0),
                    tokens_label: token_label(total.tokens),
                    token_share_label: share_label(total.tokens, tokens),
                    factor_label: factor_label(per_token / unit.max(f64::MIN_POSITIVE)),
                    cost_share_label: share_label(total.cost, cost),
                    token_width: total.tokens as f64 / tokens.max(1) as f64 * 100.0,
                    cost_width: total.cost as f64 / cost.max(1) as f64 * 100.0,
                }
            })
            .collect(),
    }
}

/// What one token of each kind counts as per model, against one new input token of Sonnet.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenFactorTableView {
    pub models: Vec<&'static str>,
    pub rows: Vec<TokenFactorRowView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenFactorRowView {
    pub label: &'static str,
    pub tone: usize,
    pub factors: Vec<String>,
}

pub fn token_factor_table() -> TokenFactorTableView {
    let unit = unit_cost().max(f64::MIN_POSITIVE);
    let models = [
        ("Opus", "claude-opus-5-5"),
        ("Sonnet", "claude-sonnet-5-5"),
        ("Haiku", "claude-haiku-5-5"),
        ("Fable", "claude-fable-5-2"),
    ];
    TokenFactorTableView {
        models: models.iter().map(|(family, _)| *family).collect(),
        rows: TokenKindEnum::ALL
            .into_iter()
            .enumerate()
            .map(|(tone, kind)| TokenFactorRowView {
                label: kind.label(),
                tone,
                factors: models
                    .iter()
                    .map(|(_, model)| factor_label(cost_per_token(model, kind) / unit))
                    .collect(),
            })
            .collect(),
    }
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
/// Adds up the tokens and cost per name, most costly first.
pub fn tally(entries: impl Iterator<Item = (String, u64, u64)>) -> Vec<UsageShareEntity> {
    let mut totals: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for (name, tokens, cost) in entries {
        let entry = totals.entry(name).or_default();
        entry.0 += tokens;
        entry.1 += cost;
    }
    let mut shares: Vec<_> = totals
        .into_iter()
        .filter(|(_, (tokens, _))| *tokens > 0)
        .map(|(name, (tokens, cost))| UsageShareEntity { name, tokens, cost })
        .collect();
    shares.sort_by_key(|share| (std::cmp::Reverse(share.cost), std::cmp::Reverse(share.tokens)));
    shares
}

/// The model family of a model id, such as `Opus` for `claude-opus-5-5`.
pub fn model_family(model: &str) -> String {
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
