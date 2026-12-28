use laravel::time::{SignedDuration, Timestamp};

use crate::session::entities::SessionTokenKindsEntity;

/// How far a total estimated from measurements can be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageConfidenceEnum {
    Unmeasured,
    Rough,
    Fair,
    Reliable,
}

impl UsageConfidenceEnum {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unmeasured => "Nog geen meting",
            Self::Rough => "ruwe schatting",
            Self::Fair => "redelijk",
            Self::Reliable => "betrouwbaar",
        }
    }
}

/// Tokens counted at the moment of a measurement, beside the percentage Claude showed then.
#[derive(Clone, Copy)]
pub struct UsageSampleObject {
    pub tokens: u64,
    pub percent: f64,
    /// The step Claude gave the percentage in: 0.1 or 1.
    pub step: f64,
}

/// The latest measurement of each limit Claude gave, a window or the part of it after a reset, oldest first.
pub struct UsageEstimateFactsObject {
    pub samples: Vec<UsageSampleObject>,
}

/// The estimated total of one limit.
#[derive(Clone, Debug, PartialEq)]
pub struct UsageEstimateDecisionObject {
    pub total: Option<u64>,
    /// How far the total may be off from the rounding of the percentages it adds up, as a share of it.
    pub margin: f64,
    pub confidence: UsageConfidenceEnum,
    /// The percentage points the total adds up.
    pub points: f64,
    /// How many limits the total adds up.
    pub limits: usize,
}

/// Whether Claude's limits could be read just now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageReadEnum {
    Read,
    Unread,
}

/// Whether Hexcode is measuring Claude's limits, and if not, why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageMeasuringEnum {
    Measuring,
    /// Claude Code's sign-in on this computer has ended.
    SignedOut,
    /// Claude Code has no sign-in on this computer.
    NoSignIn,
    /// Claude could not be read with a sign-in that has not ended.
    Unreachable,
}

impl UsageMeasuringEnum {
    /// The warning shown while Hexcode does not measure; empty while it does.
    pub fn label(self) -> &'static str {
        match self {
            Self::Measuring => "",
            Self::SignedOut => {
                "Claude Code is uitgelogd, dus Hexcode meet je limieten niet. Start claude in een terminal en log in met /login."
            }
            Self::NoSignIn => {
                "Er is geen inlog van Claude Code op deze computer, dus Hexcode meet je limieten niet. Start claude in een terminal en log in."
            }
            Self::Unreachable => {
                "Claude is nu niet te bereiken, dus Hexcode meet je limieten niet. De cijfers zijn geschat uit tokens."
            }
        }
    }
}

/// The facts about measuring Claude's limits.
pub struct UsageMeasuringFactsObject {
    pub read: UsageReadEnum,
    /// Whether a measurement was stored in the last [`UsageMeasuringPolicy::RECENT_MINUTES`] minutes.
    pub measured_recently: bool,
    /// Whether Claude Code's sign-in has ended; `None` when there is no sign-in.
    pub sign_in_ended: Option<bool>,
}

/// Decides whether Hexcode is measuring Claude's limits, and if not, why.
pub struct UsageMeasuringPolicy;

impl UsageMeasuringPolicy {
    /// How recent a measurement keeps a single unread moment from counting as not measuring.
    pub const RECENT_MINUTES: i64 = 15;

    pub fn decide(&self, facts: UsageMeasuringFactsObject) -> UsageMeasuringEnum {
        match (facts.read, facts.sign_in_ended) {
            (UsageReadEnum::Read, _) => UsageMeasuringEnum::Measuring,
            (UsageReadEnum::Unread, Some(false)) if facts.measured_recently => UsageMeasuringEnum::Measuring,
            (UsageReadEnum::Unread, Some(true)) => UsageMeasuringEnum::SignedOut,
            (UsageReadEnum::Unread, None) => UsageMeasuringEnum::NoSignIn,
            (UsageReadEnum::Unread, Some(false)) => UsageMeasuringEnum::Unreachable,
        }
    }
}

/// Estimates the total of a limit from tokens counted against the percentage Claude showed.
pub struct UsageEstimatePolicy;

impl UsageEstimatePolicy {
    /// The largest share an estimate may be off, from the step Claude rounds its percentage to, and still count.
    const MOST_MARGIN: f64 = 0.05;

    /// Whether a share is high enough, against the step it was rounded to, to estimate the limit from.
    pub fn counts(sample: &UsageSampleObject) -> bool {
        sample.percent > 0.0 && sample.step / 2.0 / sample.percent <= Self::MOST_MARGIN
    }

    /// How far an earlier limit may differ from the total before it counts as a limit Claude changed.
    const CHANGED_BY: f64 = 0.25;

    /// The points both a limit and the total need before a difference between them counts as a change.
    const CHANGE_POINTS: f64 = 10.0;

    /// The points the latest limit needs to stand on its own, so its total agrees with the share Claude shows.
    const OWN_POINTS: f64 = 10.0;

    /// Takes the latest limit on its own once it has [`Self::OWN_POINTS`]; before that, adds up the limits from
    /// the latest back, as long as Claude kept the limit the same: all tokens over all percentage points, so every
    /// limit counts for as much as it was used.
    pub fn decide(&self, facts: UsageEstimateFactsObject) -> UsageEstimateDecisionObject {
        let mut tokens = 0.0;
        let mut points = 0.0;
        let mut steps = 0.0;
        let mut limits = 0;
        for sample in facts
            .samples
            .iter()
            .rev()
            .filter(|sample| Self::counts(sample) && sample.tokens > 0)
        {
            let own = sample.tokens as f64 / sample.percent;
            if points >= Self::CHANGE_POINTS
                && sample.percent >= Self::CHANGE_POINTS
                && ((own - tokens / points) / (tokens / points)).abs() > Self::CHANGED_BY
            {
                break;
            }
            tokens += sample.tokens as f64;
            points += sample.percent;
            steps += sample.step;
            limits += 1;
            if limits == 1 && points >= Self::OWN_POINTS {
                break;
            }
        }
        if limits == 0 {
            return UsageEstimateDecisionObject {
                total: None,
                margin: 0.0,
                confidence: UsageConfidenceEnum::Unmeasured,
                points,
                limits,
            };
        }
        let margin = steps / points;
        let confidence = match points {
            points if points < 20.0 => UsageConfidenceEnum::Rough,
            points if points >= 50.0 && margin <= 0.1 => UsageConfidenceEnum::Reliable,
            _ => UsageConfidenceEnum::Fair,
        };
        UsageEstimateDecisionObject {
            total: Some((tokens / points * 100.0).round() as u64),
            margin,
            confidence,
            points,
            limits,
        }
    }
}

/// Where a limit is heading by the time its window resets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsagePaceEnum {
    /// No estimated total yet, or no known reset.
    Unknown,
    Calm,
    Tight,
    RunsOut,
}

impl UsagePaceEnum {
    pub fn tone(self) -> &'static str {
        match self {
            Self::Unknown => "quiet",
            Self::Calm => "green",
            Self::Tight => "gold",
            Self::RunsOut => "red",
        }
    }
}

/// What is known about one limit right now.
pub struct UsagePaceFactsObject {
    pub used: u64,
    pub total: Option<u64>,
    pub window_start: Timestamp,
    /// When the window resets; `None` when no measurement says so.
    pub window_end: Option<Timestamp>,
    pub now: Timestamp,
}

/// The pace of one limit.
#[derive(Clone, Debug, PartialEq)]
pub struct UsagePaceDecisionObject {
    pub pace: UsagePaceEnum,
    /// The share of the total in use at the reset at today's pace.
    pub projected_share: Option<f64>,
    /// When the limit is reached at today's pace, before the reset.
    pub runs_out_at: Option<Timestamp>,
}

/// Projects today's pace to the reset of a window.
pub struct UsagePacePolicy;

impl UsagePacePolicy {
    /// A projection above this share of the total is tight.
    const TIGHT_SHARE: f64 = 0.85;
    /// The pace is measured over at least this long, so one busy minute does not run the limit out.
    const SHORTEST_ELAPSED: SignedDuration = SignedDuration::from_mins(30);

    pub fn decide(&self, facts: UsagePaceFactsObject) -> UsagePaceDecisionObject {
        let unknown = UsagePaceDecisionObject {
            pace: UsagePaceEnum::Unknown,
            projected_share: None,
            runs_out_at: None,
        };
        let (Some(total), Some(window_end)) = (facts.total, facts.window_end) else {
            return unknown;
        };
        if total == 0 || window_end <= facts.now {
            return unknown;
        }
        let elapsed = facts.now.duration_since(facts.window_start).max(Self::SHORTEST_ELAPSED);
        let remaining = window_end.duration_since(facts.now);
        let rate = facts.used as f64 / elapsed.as_secs_f64();
        let projected = facts.used as f64 + rate * remaining.as_secs_f64();
        let projected_share = projected / total as f64;

        let runs_out_at = if projected_share > 1.0 && rate > 0.0 {
            let seconds_left = (total.saturating_sub(facts.used)) as f64 / rate;
            facts.now.checked_add(SignedDuration::from_secs_f64(seconds_left)).ok()
        } else {
            None
        };
        let pace = if projected_share > 1.0 {
            UsagePaceEnum::RunsOut
        } else if projected_share > Self::TIGHT_SHARE {
            UsagePaceEnum::Tight
        } else {
            UsagePaceEnum::Calm
        };
        UsagePaceDecisionObject {
            pace,
            projected_share: Some(projected_share),
            runs_out_at,
        }
    }
}

/// Whether a report from Claude adds a measurement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageReadingEnum {
    New,
    Known,
}

impl UsageReadingEnum {
    pub fn label(self) -> &'static str {
        match self {
            Self::New => "Nieuwe meting",
            Self::Known => "Al gemeten",
        }
    }
}

/// The percentages and reset moments of one report or measurement.
#[derive(Clone, Copy, PartialEq)]
pub struct UsageReadingObject {
    pub week_percent: f64,
    pub week_resets_at: Timestamp,
    pub five_hour_percent: f64,
    pub five_hour_resets_at: Timestamp,
}

pub struct UsageReadingFactsObject {
    pub reported: UsageReadingObject,
    /// The most recent stored measurement, `None` when there is none.
    pub latest: Option<UsageReadingObject>,
}

/// Stores a report only when Claude reported something the latest measurement does not already say.
pub struct UsageReadingPolicy;

impl UsageReadingPolicy {
    pub fn decide(&self, facts: UsageReadingFactsObject) -> UsageReadingEnum {
        if facts.latest == Some(facts.reported) {
            UsageReadingEnum::Known
        } else {
            UsageReadingEnum::New
        }
    }
}

/// What a measurement says about the count of its window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageResetEnum {
    /// The measurement belongs to another window than the one before.
    NewWindow,
    /// The count went on from the measurement before.
    Continued,
    /// The count started over inside the window: a reset the user took.
    Reset,
}

impl UsageResetEnum {
    pub fn label(self) -> &'static str {
        match self {
            Self::NewWindow => "Nieuw venster",
            Self::Continued => "Doorgeteld",
            Self::Reset => "Gereset",
        }
    }
}

/// Two measurements one after the other, each with the reset of its window and the share it gave.
pub struct UsageResetFactsObject {
    pub previous_resets_at: Timestamp,
    pub previous_percent: f64,
    pub resets_at: Timestamp,
    pub percent: f64,
}

/// Tells a new window by its reset, and a count reset by a share that drops while the window keeps its reset:
/// within one window Claude's share only rises.
pub struct UsageResetPolicy;

impl UsageResetPolicy {
    /// The drop, in points, that rounding never explains.
    const LEAST_DROP: f64 = 2.0;

    pub fn decide(&self, facts: UsageResetFactsObject) -> UsageResetEnum {
        let same_window =
            facts.resets_at.duration_since(facts.previous_resets_at).abs() < SignedDuration::from_hours(1);
        if !same_window {
            UsageResetEnum::NewWindow
        } else if facts.percent < facts.previous_percent - Self::LEAST_DROP {
            UsageResetEnum::Reset
        } else {
            UsageResetEnum::Continued
        }
    }
}

/// Whether Claude changed a limit between two measured windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageLimitChangeEnum {
    Unmeasured,
    Same,
    Raised,
    Lowered,
}

impl UsageLimitChangeEnum {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unmeasured => "Nog niet te zeggen",
            Self::Same => "Gelijk gebleven",
            Self::Raised => "Verhoogd",
            Self::Lowered => "Verlaagd",
        }
    }

    pub fn tone(self) -> &'static str {
        match self {
            Self::Unmeasured | Self::Same => "muted",
            Self::Raised => "green",
            Self::Lowered => "red",
        }
    }
}

/// The tokens Claude released for one window, with how far it may be off as a share of it.
#[derive(Clone, Copy)]
pub struct UsageReleaseObject {
    pub tokens: u64,
    pub margin: f64,
}

/// The windows of one limit, oldest first; `None` for a window without a measurement.
pub struct UsageLimitChangeFactsObject {
    pub releases: Vec<Option<UsageReleaseObject>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UsageLimitChangeDecisionObject {
    pub change: UsageLimitChangeEnum,
    /// The last measured window against the one measured before it: 0.18 is 18% more.
    pub difference: f64,
    /// The index of the window it was compared with.
    pub compared_with: Option<usize>,
}

/// Calls a limit changed when the last two measured windows differ by more than both their margins together,
/// with room for a mix of token kinds that differs between windows; with fewer than three measured windows one
/// odd measurement would decide it.
pub struct UsageLimitChangePolicy;

impl UsageLimitChangePolicy {
    /// The share two windows may differ by on top of their margins, as the same limit buys more cached tokens.
    const MIX_ROOM: f64 = 0.1;
    const FEWEST_MEASURED: usize = 3;

    pub fn decide(&self, facts: UsageLimitChangeFactsObject) -> UsageLimitChangeDecisionObject {
        let measured: Vec<(usize, UsageReleaseObject)> = facts
            .releases
            .iter()
            .enumerate()
            .rev()
            .filter_map(|(index, release)| release.map(|release| (index, release)))
            .collect();
        let (Some(&(_, last)), Some(&(index, earlier)), true) = (
            measured.first(),
            measured.get(1),
            measured.len() >= Self::FEWEST_MEASURED,
        ) else {
            return UsageLimitChangeDecisionObject {
                change: UsageLimitChangeEnum::Unmeasured,
                difference: 0.0,
                compared_with: None,
            };
        };
        let difference = last.tokens as f64 / earlier.tokens.max(1) as f64 - 1.0;
        let room = last.margin + earlier.margin + Self::MIX_ROOM;
        let change = if difference > room {
            UsageLimitChangeEnum::Raised
        } else if difference < -room {
            UsageLimitChangeEnum::Lowered
        } else {
            UsageLimitChangeEnum::Same
        };
        UsageLimitChangeDecisionObject {
            change,
            difference,
            compared_with: Some(index),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tokens: u64) -> Option<UsageReleaseObject> {
        Some(UsageReleaseObject { tokens, margin: 0.01 })
    }

    #[test]
    fn usage_limit_change_policy_is_unmeasured_with_two_windows() {
        let decision = UsageLimitChangePolicy.decide(UsageLimitChangeFactsObject {
            releases: vec![release(100), None, release(200)],
        });

        assert_eq!(decision.change, UsageLimitChangeEnum::Unmeasured);
    }

    #[test]
    fn usage_limit_change_policy_is_same_within_the_margins() {
        let decision = UsageLimitChangePolicy.decide(UsageLimitChangeFactsObject {
            releases: vec![release(100), release(100), release(104)],
        });

        assert_eq!(decision.change, UsageLimitChangeEnum::Same);
    }

    #[test]
    fn usage_limit_change_policy_is_raised_beyond_the_margins() {
        let decision = UsageLimitChangePolicy.decide(UsageLimitChangeFactsObject {
            releases: vec![release(100), release(100), None, release(120)],
        });

        assert_eq!(decision.change, UsageLimitChangeEnum::Raised);
        assert_eq!(decision.compared_with, Some(1));
    }

    #[test]
    fn usage_limit_change_policy_is_lowered_beyond_the_margins() {
        let decision = UsageLimitChangePolicy.decide(UsageLimitChangeFactsObject {
            releases: vec![release(100), release(100), release(80)],
        });

        assert_eq!(decision.change, UsageLimitChangeEnum::Lowered);
    }

    fn sample(tokens: u64, percent: f64) -> UsageSampleObject {
        UsageSampleObject {
            tokens,
            percent,
            step: 1.0,
        }
    }

    #[test]
    fn usage_estimate_policy_is_unmeasured_without_samples() {
        let decision = UsageEstimatePolicy.decide(UsageEstimateFactsObject { samples: Vec::new() });

        assert_eq!(decision.confidence, UsageConfidenceEnum::Unmeasured);
        assert_eq!(decision.total, None);
    }

    #[test]
    fn usage_estimate_policy_is_rough_after_one_sample() {
        let decision = UsageEstimatePolicy.decide(UsageEstimateFactsObject {
            samples: vec![sample(1_000, 10.0)],
        });

        assert_eq!(decision.total, Some(10_000));
        assert_eq!(decision.confidence, UsageConfidenceEnum::Rough);
    }

    #[test]
    fn usage_estimate_policy_is_reliable_from_fifty_points() {
        let samples = vec![sample(1_000, 10.0), sample(2_050, 20.0), sample(6_000, 60.0)];

        let decision = UsageEstimatePolicy.decide(UsageEstimateFactsObject { samples });

        assert_eq!(decision.confidence, UsageConfidenceEnum::Reliable);
    }

    #[test]
    fn usage_estimate_policy_is_fair_when_samples_disagree() {
        let samples = vec![sample(1_000, 10.0), sample(4_000, 20.0), sample(3_000, 30.0)];

        let decision = UsageEstimatePolicy.decide(UsageEstimateFactsObject { samples });

        assert_eq!(decision.confidence, UsageConfidenceEnum::Fair);
    }

    #[test]
    fn usage_estimate_policy_skips_a_percentage_too_low_to_count() {
        let decision = UsageEstimatePolicy.decide(UsageEstimateFactsObject {
            samples: vec![sample(500, 1.0)],
        });

        assert_eq!(decision.confidence, UsageConfidenceEnum::Unmeasured);
    }

    fn pace(used: u64, elapsed_hours: i64, remaining_hours: i64) -> UsagePaceDecisionObject {
        let now = Timestamp::from_second(1_000_000_000).unwrap();
        UsagePacePolicy.decide(UsagePaceFactsObject {
            used,
            total: Some(1_000),
            window_start: now.checked_sub(SignedDuration::from_hours(elapsed_hours)).unwrap(),
            window_end: Some(now.checked_add(SignedDuration::from_hours(remaining_hours)).unwrap()),
            now,
        })
    }

    #[test]
    fn usage_pace_policy_is_calm_well_below_the_total() {
        assert_eq!(pace(100, 10, 10).pace, UsagePaceEnum::Calm);
    }

    #[test]
    fn usage_pace_policy_is_tight_close_to_the_total() {
        assert_eq!(pace(450, 10, 10).pace, UsagePaceEnum::Tight);
    }

    #[test]
    fn usage_pace_policy_runs_out_above_the_total() {
        let decision = pace(800, 10, 10);

        assert_eq!(decision.pace, UsagePaceEnum::RunsOut);
        assert!(decision.runs_out_at.is_some());
    }

    #[test]
    fn usage_pace_policy_is_unknown_without_a_total() {
        let now = Timestamp::from_second(1_000_000_000).unwrap();

        let decision = UsagePacePolicy.decide(UsagePaceFactsObject {
            used: 100,
            total: None,
            window_start: now,
            window_end: Some(now),
            now,
        });

        assert_eq!(decision.pace, UsagePaceEnum::Unknown);
    }

    fn reading(week_percent: f64) -> UsageReadingObject {
        let reset = Timestamp::from_second(1_000_000_000).unwrap();
        UsageReadingObject {
            week_percent,
            week_resets_at: reset,
            five_hour_percent: 38.0,
            five_hour_resets_at: reset,
        }
    }

    #[test]
    fn usage_reading_policy_stores_a_changed_report() {
        let facts = UsageReadingFactsObject {
            reported: reading(11.0),
            latest: Some(reading(10.0)),
        };

        assert_eq!(UsageReadingPolicy.decide(facts), UsageReadingEnum::New);
    }

    #[test]
    fn usage_reading_policy_stores_the_first_report() {
        let facts = UsageReadingFactsObject {
            reported: reading(10.0),
            latest: None,
        };

        assert_eq!(UsageReadingPolicy.decide(facts), UsageReadingEnum::New);
    }

    #[test]
    fn usage_reading_policy_skips_a_known_report() {
        let facts = UsageReadingFactsObject {
            reported: reading(10.0),
            latest: Some(reading(10.0)),
        };

        assert_eq!(UsageReadingPolicy.decide(facts), UsageReadingEnum::Known);
    }
}

/// The tokens of one answer and the model that gave it.
pub struct TokenPriceFactsObject<'a> {
    pub model: &'a str,
    pub kinds: SessionTokenKindsEntity,
}

/// The version in a model id such as `claude-opus-5-6`, read after the family name: `(5, 6)`, or `(5, 0)` when
/// only the major version is given.
fn model_version(model: &str, family: &str) -> Option<(u32, u32)> {
    let after = model.split(&format!("{family}-")).nth(1)?;
    let mut numbers = after
        .split('-')
        .map_while(|part| part.parse::<u32>().ok().filter(|number| *number < 100));
    let major = numbers.next()?;
    Some((major, numbers.next().unwrap_or(0)))
}

/// What an answer would cost on the Claude API.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenPriceDecisionObject {
    /// The cost in millionths of a dollar.
    pub cost: u64,
}

/// Prices an answer by the Claude API price list: input, output and cache reads per model, a cache write at
/// 1.25 times the input price when kept five minutes and twice the input price when kept an hour.
pub struct TokenPricePolicy;

impl TokenPricePolicy {
    pub fn decide(&self, facts: TokenPriceFactsObject<'_>) -> TokenPriceDecisionObject {
        let model = facts.model;
        // A version later than the price list knows costs what the latest version on it costs.
        let at_least =
            |family: &str, version: (u32, u32)| model_version(model, family).is_some_and(|found| found >= version);
        // Dollars per million tokens: input, output, cache read.
        let (input, output, cache_read) = if at_least("fable", (5, 2)) || at_least("mythos", (5, 2)) {
            (8.0, 40.0, 0.2)
        } else if model.contains("fable") || model.contains("mythos") {
            (10.0, 50.0, 1.0)
        } else if at_least("opus", (5, 5)) {
            (4.0, 20.0, 0.2)
        } else if model.contains("opus") {
            (5.0, 25.0, 0.5)
        } else if at_least("sonnet", (5, 5)) {
            (2.0, 10.0, 0.1)
        } else if at_least("sonnet", (5, 0)) {
            (2.0, 10.0, 0.2)
        } else if model.contains("sonnet") {
            (3.0, 15.0, 0.3)
        } else if at_least("haiku", (5, 5)) {
            (0.1, 0.5, 0.01)
        } else if model.contains("haiku") {
            (1.0, 5.0, 0.1)
        } else {
            (0.0, 0.0, 0.0)
        };
        let kinds = facts.kinds;
        let write_5m = kinds.cache_write.saturating_sub(kinds.cache_write_1h);
        let cost = kinds.input as f64 * input
            + kinds.output as f64 * output
            + kinds.cache_read as f64 * cache_read
            + write_5m as f64 * input * 1.25
            + kinds.cache_write_1h as f64 * input * 2.0;
        TokenPriceDecisionObject {
            cost: cost.round() as u64,
        }
    }
}
