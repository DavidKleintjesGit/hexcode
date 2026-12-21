use std::path::PathBuf;

use laravel::time::Timestamp;
use serde::Serialize;

use crate::labels::age_label;
use crate::usage::entities::{UsageChartPointView, model_family, token_label};

/// Claude Desktop's id of a session, such as `local_b8356c35-…`.
#[derive(Clone, PartialEq, Eq)]
pub struct SessionId(pub String);

/// A Code session in Claude Desktop.
pub struct SessionEntity {
    pub id: SessionId,
    pub cli_session_ids: Vec<String>,
    pub title: String,
    pub folder: PathBuf,
    pub project: Option<String>,
    pub working_copy: Option<String>,
    pub branch: Option<String>,
    pub running: bool,
    pub turns: u32,
    pub last_activity_at: Timestamp,
}

pub struct SessionEntityCollection(pub Vec<SessionEntity>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub id: String,
    pub name: String,
    pub project: String,
    pub branch: String,
    pub running: bool,
    pub turns: u32,
    pub age: String,
}

impl SessionEntity {
    pub fn to_view(&self, now: Timestamp) -> SessionView {
        SessionView {
            id: self.id.0.clone(),
            name: self.title.clone(),
            project: self.project.clone().unwrap_or_default(),
            branch: self
                .branch
                .clone()
                .or_else(|| self.working_copy.clone())
                .unwrap_or_default(),
            running: self.running,
            turns: self.turns,
            age: age_label(self.last_activity_at, now),
        }
    }
}

impl SessionEntityCollection {
    pub fn to_view(&self, now: Timestamp) -> Vec<SessionView> {
        self.0
            .iter()
            .map(|session_entity| session_entity.to_view(now))
            .collect()
    }
}

/// The tokens of one answer, or of many added up, by how Claude Code was billed for them.
#[derive(Default, Clone, Copy)]
pub struct SessionTokenKindsEntity {
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
}

impl SessionTokenKindsEntity {
    pub fn add(&mut self, other: Self) {
        self.input += other.input;
        self.output += other.output;
        self.cache_write += other.cache_write;
        self.cache_read += other.cache_read;
    }

    pub fn total(self) -> u64 {
        self.input + self.output + self.cache_write + self.cache_read
    }

    /// What Claude read for this answer: the whole conversation so far.
    pub fn context(self) -> u64 {
        self.input + self.cache_write + self.cache_read
    }
}

/// One answer of Claude in a session.
pub struct SessionStepEntity {
    pub at: Option<Timestamp>,
    pub model: String,
    pub kinds: SessionTokenKindsEntity,
    /// The index of the message of the person this answer followed.
    pub prompt: Option<usize>,
}

/// A message the person typed.
pub struct SessionPromptEntity {
    pub text: String,
    pub at: Option<Timestamp>,
}

/// One tool result that went into the conversation.
pub struct SessionFillEntity {
    pub family: &'static str,
    pub characters: u64,
    /// The number of steps Claude had taken when the result came in.
    pub step: usize,
}

/// What a session's logs say about where its tokens went.
#[derive(Default)]
pub struct SessionLogEntity {
    pub steps: Vec<SessionStepEntity>,
    pub prompts: Vec<SessionPromptEntity>,
    /// The step counts at which the conversation was summarised.
    pub compactions: Vec<usize>,
    /// The tool results that went into the conversation, in the order they came.
    pub fills: Vec<SessionFillEntity>,
    /// The tokens of the session's sub-agents.
    pub agent_kinds: SessionTokenKindsEntity,
}

/// One session with its logs, its task and the other sessions of that task.
pub struct SessionUsageEntity {
    pub session: SessionEntity,
    pub task: Option<String>,
    pub log: SessionLogEntity,
    /// The other sessions of the same task with their tokens, most recent first.
    pub others: Vec<(SessionEntity, u64)>,
}

/// The size above which a conversation counts as large.
const LARGE_CONTEXT: u64 = 150_000;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionTileView {
    pub label: &'static str,
    pub value: String,
    pub sub: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionShareView {
    pub name: String,
    pub value_label: String,
    pub share_label: String,
    pub width: f64,
    pub tone: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSizeChartView {
    pub points: Vec<UsageChartPointView>,
    /// The values along the side, from the bottom up.
    pub y_ticks: Vec<SessionAxisTickView>,
    /// The largest size the session reached.
    pub peak: UsageChartPointView,
    pub peak_label: String,
    pub limit_y: f64,
    pub limit_label: String,
    pub compactions: Vec<f64>,
    pub over_label: String,
    pub over: bool,
    pub start_label: String,
    pub middle_label: String,
    pub end_label: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionAxisTickView {
    pub y: f64,
    pub label: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionPromptView {
    pub text: String,
    pub moment_label: String,
    pub steps_label: String,
    pub tokens: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionOtherView {
    pub id: String,
    pub name: String,
    pub running: bool,
    pub meta: String,
    pub tokens: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionUsageView {
    pub session: SessionView,
    pub task: Option<String>,
    pub total: u64,
    pub tiles: Vec<SessionTileView>,
    pub kinds: Vec<SessionShareView>,
    pub chart: Option<SessionSizeChartView>,
    pub fills: Vec<SessionShareView>,
    pub prompts: Vec<SessionPromptView>,
    pub others: Vec<SessionOtherView>,
}

impl SessionUsageEntity {
    pub fn to_view(&self, now: Timestamp) -> SessionUsageView {
        let log = &self.log;
        let mut kinds = log.agent_kinds;
        for step in &log.steps {
            kinds.add(step.kinds);
        }
        let total = kinds.total();
        let steps = log.steps.len();
        let average_context = if steps == 0 {
            0
        } else {
            log.steps.iter().map(|step| step.kinds.context()).sum::<u64>() / steps as u64
        };
        let mut per_model: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
        for step in log.steps.iter().filter(|step| !step.model.starts_with('<')) {
            *per_model.entry(model_family(&step.model)).or_default() += step.kinds.total();
        }
        let main_model = per_model.iter().max_by_key(|(_, tokens)| **tokens);
        let first = log.steps.iter().find_map(|step| step.at);
        let last = log.steps.iter().rev().find_map(|step| step.at);

        let mut prompt_costs: Vec<(usize, u64, usize)> =
            log.prompts.iter().enumerate().map(|(index, _)| (index, 0, 0)).collect();
        for step in &log.steps {
            if let Some(cost) = step.prompt.and_then(|index| prompt_costs.get_mut(index)) {
                cost.1 += step.kinds.total();
                cost.2 += 1;
            }
        }
        prompt_costs.sort_by_key(|(_, tokens, _)| std::cmp::Reverse(*tokens));

        // Estimates what each part of the conversation cost: its tokens (about four characters each) times the
        // steps that read it again before the next summary. The context of the first step is the fixed base
        // that every step reads; what tools and the base do not explain is the conversation itself.
        let main_total: u64 = log.steps.iter().map(|step| step.kinds.total()).sum();
        let base = log.steps.first().map_or(0, |step| step.kinds.context());
        let base_cost = base.saturating_mul(steps as u64);
        let mut tool_costs: std::collections::BTreeMap<&'static str, u64> = std::collections::BTreeMap::new();
        for fill in &log.fills {
            let read_until = log
                .compactions
                .iter()
                .copied()
                .find(|compaction| *compaction > fill.step)
                .unwrap_or(steps);
            let reads = read_until.saturating_sub(fill.step) as u64;
            *tool_costs.entry(fill.family).or_default() += (fill.characters / 4).saturating_mul(reads);
        }
        let explained = base_cost + tool_costs.values().sum::<u64>();
        let scale = if explained > main_total {
            main_total as f64 / explained as f64
        } else {
            1.0
        };
        let mut costs: Vec<(String, u64)> = tool_costs
            .into_iter()
            .map(|(family, cost)| (family.to_owned(), (cost as f64 * scale) as u64))
            .collect();
        costs.push((
            "Vaste basis: instructies, hulpmiddelen en regels".to_owned(),
            (base_cost as f64 * scale) as u64,
        ));
        let assigned: u64 = costs.iter().map(|(_, cost)| cost).sum();
        costs.push((
            "Gesprek: berichten, antwoorden en samenvattingen".to_owned(),
            main_total.saturating_sub(assigned),
        ));
        costs.push(("Werk van subagents".to_owned(), log.agent_kinds.total()));
        costs.retain(|(_, cost)| *cost > 0);
        costs.sort_by_key(|(_, cost)| std::cmp::Reverse(*cost));

        SessionUsageView {
            session: self.session.to_view(now),
            task: self.task.clone(),
            total,
            tiles: vec![
                SessionTileView {
                    label: "Stappen van Claude",
                    value: format_count(steps as u64),
                    sub: format!("bij {} berichten van jou", log.prompts.len()),
                },
                SessionTileView {
                    label: "Gem. sessiegrootte",
                    value: token_label(average_context),
                    sub: "per stap opnieuw gelezen".to_owned(),
                },
                SessionTileView {
                    label: "Model",
                    value: main_model.map_or_else(|| "–".to_owned(), |(name, _)| name.clone()),
                    sub: match (main_model, per_model.len()) {
                        (_, 0 | 1) => "alle stappen".to_owned(),
                        (Some((_, tokens)), _) => {
                            format!(
                                "{}% van de tokens",
                                (*tokens as f64 / total.max(1) as f64 * 100.0).round()
                            )
                        }
                        (None, _) => String::new(),
                    },
                },
                SessionTileView {
                    label: "Duur",
                    value: match first.zip(last) {
                        Some((first, last)) => duration_label(last.duration_since(first).as_mins()),
                        None => "–".to_owned(),
                    },
                    sub: match first.zip(last) {
                        Some((first, last)) => format!("{} – {}", moment_label(first), moment_label(last)),
                        None => String::new(),
                    },
                },
            ],
            kinds: [
                ("Uit cache gelezen", kinds.cache_read),
                ("In cache gezet", kinds.cache_write),
                ("Antwoorden", kinds.output),
                ("Nieuwe invoer", kinds.input),
            ]
            .into_iter()
            .enumerate()
            .map(|(tone, (name, tokens))| SessionShareView {
                name: name.to_owned(),
                value_label: token_label(tokens),
                share_label: format!("{}%", (tokens as f64 / total.max(1) as f64 * 100.0).round()),
                width: tokens as f64 / total.max(1) as f64 * 100.0,
                tone: if tone == 3 { 4 } else { tone },
            })
            .collect(),
            chart: self.size_chart(),
            fills: costs
                .into_iter()
                .enumerate()
                .map(|(tone, (name, cost))| SessionShareView {
                    name,
                    value_label: format!("≈ {}", token_label(cost)),
                    share_label: format!("{}%", (cost as f64 / total.max(1) as f64 * 100.0).round()),
                    width: cost as f64 / total.max(1) as f64 * 100.0,
                    tone: tone.min(4),
                })
                .collect(),
            prompts: prompt_costs
                .into_iter()
                .filter(|(_, tokens, _)| *tokens > 0)
                .map(|(index, tokens, steps)| SessionPromptView {
                    text: log.prompts[index].text.clone(),
                    moment_label: log.prompts[index].at.map(moment_label).unwrap_or_default(),
                    steps_label: format!("{steps} stappen"),
                    tokens,
                })
                .collect(),
            others: self
                .others
                .iter()
                .map(|(other, tokens)| SessionOtherView {
                    id: other.id.0.clone(),
                    name: other.title.clone(),
                    running: other.running,
                    meta: format!("{} beurten · {}", other.turns, age_label(other.last_activity_at, now)),
                    tokens: *tokens,
                })
                .collect(),
        }
    }

    fn size_chart(&self) -> Option<SessionSizeChartView> {
        let steps = &self.log.steps;
        if steps.len() < 2 {
            return None;
        }
        let (peak_index, largest) = steps
            .iter()
            .map(|step| step.kinds.context())
            .enumerate()
            .max_by_key(|(_, size)| *size)
            .unwrap_or((0, 0));
        let step_size = [50_000, 100_000, 200_000, 250_000, 500_000]
            .into_iter()
            .find(|size| largest.max(LARGE_CONTEXT) / size <= 5)
            .unwrap_or(1_000_000);
        let top = (largest.max(LARGE_CONTEXT) / step_size + 1) as f64 * step_size as f64;
        let span = (steps.len() - 1) as f64;
        let every = (steps.len() / 400).max(1);
        let points = steps
            .iter()
            .enumerate()
            .filter(|(index, _)| index.is_multiple_of(every) || *index == steps.len() - 1)
            .map(|(index, step)| UsageChartPointView {
                x: index as f64 / span * 100.0,
                y: step.kinds.context() as f64 / top * 100.0,
            })
            .collect();
        let over = steps.iter().filter(|step| step.kinds.context() > LARGE_CONTEXT).count();
        let local_day = |moment: Timestamp| moment.to_zoned_datetime(laravel::time::tz::TimeZone::system()).date();
        let one_day = match (
            steps.first().and_then(|step| step.at),
            steps.last().and_then(|step| step.at),
        ) {
            (Some(first), Some(last)) => local_day(first) == local_day(last),
            _ => true,
        };
        let at_label = |index: usize| {
            let time = steps.get(index).and_then(|step| step.at).map(|moment| {
                if one_day {
                    clock_label(moment)
                } else {
                    day_clock_label(moment)
                }
            });
            match time {
                Some(time) => format!("{time} · stap {}", format_count(index as u64 + 1)),
                None => format!("stap {}", format_count(index as u64 + 1)),
            }
        };
        Some(SessionSizeChartView {
            points,
            y_ticks: (0..)
                .map(|index| index * step_size)
                .take_while(|value| (*value as f64) < top)
                .map(|value| SessionAxisTickView {
                    y: value as f64 / top * 100.0,
                    label: token_label(value),
                })
                .collect(),
            peak: UsageChartPointView {
                x: peak_index as f64 / span * 100.0,
                y: largest as f64 / top * 100.0,
            },
            peak_label: format!("hoogst {}", token_label(largest)),
            limit_y: LARGE_CONTEXT as f64 / top * 100.0,
            limit_label: token_label(LARGE_CONTEXT),
            compactions: self
                .log
                .compactions
                .iter()
                .map(|step| *step as f64 / span * 100.0)
                .collect(),
            over_label: if over == 0 {
                format!("Nooit boven {}", token_label(LARGE_CONTEXT))
            } else {
                format!(
                    "{} stappen boven {}",
                    format_count(over as u64),
                    token_label(LARGE_CONTEXT)
                )
            },
            over: over > 0,
            start_label: at_label(0),
            middle_label: format!("stap {}", format_count(steps.len() as u64 / 2)),
            end_label: at_label(steps.len() - 1),
        })
    }
}

/// A count with a dot per thousand: `1.834`.
fn format_count(count: u64) -> String {
    let digits = count.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(digit);
    }
    grouped
}

fn duration_label(minutes: i64) -> String {
    match (minutes / 1_440, minutes / 60 % 24, minutes % 60) {
        (0, 0, minutes) => format!("{minutes} min"),
        (0, hours, 0) => format!("{hours} u"),
        (0, hours, minutes) => format!("{hours} u {minutes} min"),
        (1, hours, _) => format!("1 dag {hours} u"),
        (days, hours, _) => format!("{days} dagen {hours} u"),
    }
}

/// A moment as `14:05` with its date in front when it is not today: `8 dec 14:05`.
fn moment_label(moment: Timestamp) -> String {
    let zone = laravel::time::tz::TimeZone::system();
    let zoned = moment.to_zoned_datetime(zone.clone());
    if zoned.date() == laravel::now().timestamp().to_zoned_datetime(zone).date() {
        clock_label(moment)
    } else {
        day_clock_label(moment)
    }
}

/// A moment with its date: `8 dec 14:05`.
fn day_clock_label(moment: Timestamp) -> String {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mrt", "apr", "mei", "jun", "jul", "aug", "sep", "okt", "nov", "dec",
    ];
    let zoned = moment.to_zoned_datetime(laravel::time::tz::TimeZone::system());
    format!(
        "{} {} {}",
        zoned.day(),
        MONTHS[(zoned.month() - 1) as usize],
        clock_label(moment)
    )
}

fn clock_label(moment: Timestamp) -> String {
    moment
        .to_zoned_datetime(laravel::time::tz::TimeZone::system())
        .strftime("%H:%M")
        .to_string()
}
