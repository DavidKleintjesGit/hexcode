use std::path::PathBuf;

use laravel::time::{SignedDuration, Timestamp};
use serde::Serialize;

use crate::labels::age_label;
use crate::usage::entities::{
    TokenKindsView, UsageChartPointView, UsageMeasureEnum, kind_totals, model_family, share_label, token_kinds_view,
    token_label,
};
use crate::usage::policies::{TokenPriceFactsObject, TokenPricePolicy};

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
    /// The part of `cache_write` kept in the cache for an hour; the rest is kept for five minutes.
    pub cache_write_1h: u64,
    pub cache_read: u64,
}

impl SessionTokenKindsEntity {
    pub fn add(&mut self, other: Self) {
        self.input += other.input;
        self.output += other.output;
        self.cache_write += other.cache_write;
        self.cache_write_1h += other.cache_write_1h;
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
#[derive(Clone)]
pub struct SessionStepEntity {
    pub at: Option<Timestamp>,
    pub model: String,
    pub kinds: SessionTokenKindsEntity,
    /// The index of the message of the person this answer followed.
    pub prompt: Option<usize>,
    /// What the answer asked tools to do, as `Bash · cargo build`.
    pub actions: Vec<String>,
}

/// One answer of a sub-agent of a session.
#[derive(Clone)]
pub struct SessionAgentStepEntity {
    pub at: Option<Timestamp>,
    pub model: String,
    pub kinds: SessionTokenKindsEntity,
}

/// A message the person typed.
#[derive(Clone)]
pub struct SessionPromptEntity {
    pub text: String,
    pub at: Option<Timestamp>,
}

/// One tool result that went into the conversation.
#[derive(Clone)]
pub struct SessionFillEntity {
    pub family: &'static str,
    /// The tool call it answered, as `Read · actions.rs`.
    pub label: String,
    pub characters: u64,
    /// The number of steps Claude had taken when the result came in.
    pub step: usize,
}

/// What a session's logs say about where its tokens went.
#[derive(Default, Clone)]
pub struct SessionLogEntity {
    pub steps: Vec<SessionStepEntity>,
    pub prompts: Vec<SessionPromptEntity>,
    /// The step counts at which the conversation was summarised.
    pub compactions: Vec<usize>,
    /// The tool results that went into the conversation, in the order they came.
    pub fills: Vec<SessionFillEntity>,
    /// The answers of the session's sub-agents.
    pub agent_steps: Vec<SessionAgentStepEntity>,
    /// What the first answer read: the instructions, tools and rules every answer reads again.
    pub base: u64,
    /// The parts of the base the logs show, in characters.
    pub base_parts: SessionBasePartsEntity,
}

/// The parts of a session's fixed base its logs show, in characters; Claude Code's own instructions and the
/// tool definitions are the rest of the base.
#[derive(Default, Clone, Copy)]
pub struct SessionBasePartsEntity {
    /// The instructions of the connected MCP servers.
    pub mcp: u64,
    /// `CLAUDE.md` and the rule files.
    pub rules: u64,
    /// The list of skills.
    pub skills: u64,
    /// The memory files.
    pub memory: u64,
}

impl SessionLogEntity {
    /// The answers from `start` up to and including `end`, with the summaries and tool results they read.
    pub fn within(&self, start: Timestamp, end: Timestamp) -> Self {
        let kept: Vec<bool> = self
            .steps
            .iter()
            .map(|step| step.at.is_some_and(|at| at >= start && at <= end))
            .collect();
        // `before[index]` is how many kept answers come before answer `index`.
        let mut before = Vec::with_capacity(kept.len() + 1);
        before.push(0);
        for keep in &kept {
            before.push(before.last().copied().unwrap_or(0) + usize::from(*keep));
        }
        let renumber = |index: usize| before[index.min(kept.len())];
        Self {
            steps: self
                .steps
                .iter()
                .zip(&kept)
                .filter(|(_, keep)| **keep)
                .map(|(step, _)| step.clone())
                .collect(),
            prompts: self.prompts.clone(),
            compactions: {
                let mut compactions: Vec<usize> = self.compactions.iter().map(|index| renumber(*index)).collect();
                compactions.dedup();
                compactions.retain(|index| *index > 0 && *index < renumber(kept.len()));
                compactions
            },
            fills: self
                .fills
                .iter()
                .filter(|fill| {
                    let read_until = self
                        .compactions
                        .iter()
                        .copied()
                        .find(|compaction| *compaction > fill.step)
                        .unwrap_or(kept.len());
                    renumber(read_until) > renumber(fill.step)
                })
                .map(|fill| SessionFillEntity {
                    step: renumber(fill.step),
                    ..fill.clone()
                })
                .collect(),
            agent_steps: self
                .agent_steps
                .iter()
                .filter(|agent_step| agent_step.at.is_some_and(|at| at >= start && at <= end))
                .cloned()
                .collect(),
            base: self.base,
            base_parts: self.base_parts,
        }
    }
}

/// The stretch of a session its usage page shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SessionPeriodEnum {
    All,
    Today,
    LastPrompt,
    /// A stretch the person dragged out on the timeline.
    Chosen,
}

impl SessionPeriodEnum {
    /// The value in the page's address, as `vandaag`.
    pub fn key(self) -> &'static str {
        match self {
            Self::All => "alles",
            Self::Today => "vandaag",
            Self::LastPrompt => "laatste",
            Self::Chosen => "gekozen",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "vandaag" => Self::Today,
            "laatste" => Self::LastPrompt,
            _ => Self::All,
        }
    }
}

/// One session with its logs over the stretch shown, its task and the other sessions of that task.
pub struct SessionUsageEntity {
    pub session: SessionEntity,
    pub task: Option<String>,
    /// The answers of the stretch shown.
    pub log: SessionLogEntity,
    pub period: SessionPeriodEnum,
    /// The stretch shown, from its first to its last moment.
    pub range: (Timestamp, Timestamp),
    /// The other sessions of the same task with their tokens and what those cost, most recent first.
    pub others: Vec<(SessionEntity, u64, u64)>,
    /// The MCP servers the session had, most used first.
    pub servers: Vec<SessionServerEntity>,
    /// How many recent sessions besides this one the servers are counted over.
    pub recent_sessions: usize,
}

/// One MCP server a session had: its size, how often the session called it, and how the most recent other
/// sessions used it.
pub struct SessionServerEntity {
    pub name: String,
    /// The tokens of its instructions; `0` when only its tool names were loaded.
    pub size: u64,
    pub calls: usize,
    /// In how many of the recent other sessions it was loaded, and in how many it was called.
    pub loaded_elsewhere: usize,
    pub used_elsewhere: usize,
}

/// What one answer costs in `measure`: its tokens, or their price for the model that gave it.
pub fn usage_amount(measure: UsageMeasureEnum, model: &str, kinds: SessionTokenKindsEntity) -> u64 {
    match measure {
        UsageMeasureEnum::Count => kinds.total(),
        UsageMeasureEnum::Weight => TokenPricePolicy.decide(TokenPriceFactsObject { model, kinds }).cost,
    }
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

/// One line of a list: its tokens, and its share of what the session's tokens cost.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionShareView {
    pub name: String,
    pub tokens_label: String,
    pub cost_share_label: String,
    /// The cost against the most costly line, from 0 to 100.
    pub width: f64,
    pub tone: usize,
}

/// The MCP servers of a session: those it or recent sessions called, and those nobody called.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionServersView {
    pub used_label: String,
    pub rows: Vec<SessionServerView>,
    /// The servers called neither in this session nor in the recent other sessions.
    pub idle: Vec<String>,
    pub idle_label: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionServerView {
    pub name: String,
    pub size_label: String,
    pub status_label: String,
    /// Whether this session called it.
    pub used: bool,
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
    pub tokens_label: String,
    pub cost_share_label: String,
    /// The stretch from the prompt to Claude's last answer to it, as unix seconds, to zoom in on.
    pub from: Option<i64>,
    pub until: Option<i64>,
    pub steps: Vec<SessionStepView>,
}

/// One answer of Claude to a prompt: when, what it asked tools to do and what it cost.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStepView {
    pub time_label: String,
    pub actions: Vec<String>,
    pub tokens_label: String,
}

/// What the context held at one step: the layers it was made of and its largest pieces.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionContextMomentView {
    /// The step chip, as `Piek`.
    pub name: &'static str,
    /// The step and the context's size, as `stap 412 · 366 k`.
    pub step_label: String,
    pub layers: Vec<SessionContextLayerView>,
    pub pieces: Vec<SessionContextPieceView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionContextLayerView {
    /// `Vaste basis` or `Gesprek`.
    pub group: &'static str,
    pub name: String,
    pub size_label: String,
    pub width: f64,
    pub tone: usize,
    /// Whether the size is what the base leaves after the parts the logs show.
    pub estimated: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionContextPieceView {
    pub label: String,
    pub size_label: String,
    /// When it came in and how long it stayed, as `stap 112 · 60 stappen mee`.
    pub stay_label: String,
    /// What makes it suspect, as `2× gelezen` or `schermafbeelding`.
    pub flags: Vec<String>,
}

/// The tokens of a session over the stretch shown, in equal slices of time.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionTimelineView {
    /// The stretch as unix seconds, to turn a dragged-out part back into moments.
    pub start: i64,
    pub end: i64,
    pub start_label: String,
    pub end_label: String,
    pub bars: Vec<SessionTimelineBarView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionTimelineBarView {
    pub x: f64,
    pub width: f64,
    /// The height from 0 to 100, against the busiest slice.
    pub height: f64,
    pub tokens: u64,
    pub label: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionOtherView {
    pub id: String,
    pub name: String,
    pub running: bool,
    pub meta: String,
    pub tokens_label: String,
    /// Its share of what all sessions of the task cost.
    pub cost_share_label: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionUsageView {
    pub session: SessionView,
    pub task: Option<String>,
    pub period: &'static str,
    pub range_label: String,
    pub timeline: Option<SessionTimelineView>,
    pub total: u64,
    pub total_label: String,
    /// What the context held at the first step, at its largest and at the last step.
    pub context: Vec<SessionContextMomentView>,
    pub tiles: Vec<SessionTileView>,
    pub kinds: TokenKindsView,
    pub servers: SessionServersView,
    pub chart: Option<SessionSizeChartView>,
    pub fills: Vec<SessionShareView>,
    pub prompts: Vec<SessionPromptView>,
    pub others: Vec<SessionOtherView>,
}

impl SessionUsageEntity {
    pub fn to_view(&self, now: Timestamp) -> SessionUsageView {
        let log = &self.log;
        let kinds = kind_totals(
            log.steps.iter().map(|step| (step.model.as_str(), step.kinds)).chain(
                log.agent_steps
                    .iter()
                    .map(|agent_step| (agent_step.model.as_str(), agent_step.kinds)),
            ),
        );
        let total: u64 = kinds.iter().map(|kind| kind.tokens).sum();
        let total_cost: u64 = kinds.iter().map(|kind| kind.cost).sum();
        let step_cost = |step: &SessionStepEntity| usage_amount(UsageMeasureEnum::Weight, &step.model, step.kinds);
        let steps = log.steps.len();
        let average_context = if steps == 0 {
            0
        } else {
            log.steps.iter().map(|step| step.kinds.context()).sum::<u64>() / steps as u64
        };
        let main_tokens: u64 = log.steps.iter().map(|step| step.kinds.total()).sum();
        let mut per_model: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
        for step in log.steps.iter().filter(|step| !step.model.starts_with('<')) {
            *per_model.entry(model_family(&step.model)).or_default() += step.kinds.total();
        }
        let main_model = per_model.iter().max_by_key(|(_, tokens)| **tokens);
        let first = log.steps.iter().find_map(|step| step.at);
        let last = log.steps.iter().rev().find_map(|step| step.at);

        // Per prompt: its tokens, their cost and how many answers it took.
        let mut prompt_costs: Vec<(usize, u64, u64, usize)> = log
            .prompts
            .iter()
            .enumerate()
            .map(|(index, _)| (index, 0, 0, 0))
            .collect();
        for step in &log.steps {
            if let Some(cost) = step.prompt.and_then(|index| prompt_costs.get_mut(index)) {
                cost.1 += step.kinds.total();
                cost.2 += step_cost(step);
                cost.3 += 1;
            }
        }
        prompt_costs.sort_by_key(|(_, _, cost, _)| std::cmp::Reverse(*cost));

        let fill_costs = self.fills_in(UsageMeasureEnum::Weight);
        let mut fills: Vec<(String, u64, u64)> = self
            .fills_in(UsageMeasureEnum::Count)
            .into_iter()
            .map(|(name, tokens)| {
                let cost = fill_costs
                    .iter()
                    .find(|(cost_name, _)| *cost_name == name)
                    .map_or(0, |(_, cost)| *cost);
                (name, tokens, cost)
            })
            .collect();
        fills.sort_by_key(|(_, _, cost)| std::cmp::Reverse(*cost));
        let costliest_fill = fills.iter().map(|(_, _, cost)| *cost).max().unwrap_or(0).max(1);
        let task_cost: u64 = total_cost + self.others.iter().map(|(_, _, cost)| cost).sum::<u64>();

        SessionUsageView {
            session: self.session.to_view(now),
            task: self.task.clone(),
            period: self.period.key(),
            range_label: format!("{} – {}", moment_label(self.range.0), moment_label(self.range.1)),
            timeline: self.timeline(),
            total,
            total_label: token_label(total),
            context: self.context(),
            tiles: vec![
                SessionTileView {
                    label: "Stappen van Claude",
                    value: format_count(steps as u64),
                    sub: format!(
                        "bij {} berichten van jou",
                        prompt_costs.iter().filter(|(_, _, _, answers)| *answers > 0).count()
                    ),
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
                        (Some((_, tokens)), _) => format!(
                            "{}% van de tokens",
                            (*tokens as f64 / main_tokens.max(1) as f64 * 100.0).round()
                        ),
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
            kinds: token_kinds_view(&kinds),
            servers: self.servers_view(),
            chart: self.size_chart(),
            fills: fills
                .into_iter()
                .enumerate()
                .map(|(tone, (name, tokens, cost))| SessionShareView {
                    name,
                    tokens_label: format!("≈ {}", token_label(tokens)),
                    cost_share_label: share_label(cost, total_cost),
                    width: cost as f64 / costliest_fill as f64 * 100.0,
                    tone: tone.min(4),
                })
                .collect(),
            prompts: prompt_costs
                .into_iter()
                .filter(|(_, tokens, _, _)| *tokens > 0)
                .map(|(index, tokens, cost, steps)| {
                    let answers: Vec<&SessionStepEntity> =
                        log.steps.iter().filter(|step| step.prompt == Some(index)).collect();
                    SessionPromptView {
                        text: log.prompts[index].text.clone(),
                        moment_label: log.prompts[index].at.map(moment_label).unwrap_or_default(),
                        steps_label: format!("{steps} stappen"),
                        tokens,
                        tokens_label: token_label(tokens),
                        cost_share_label: share_label(cost, total_cost),
                        from: log.prompts[index]
                            .at
                            .or_else(|| answers.first().and_then(|step| step.at))
                            .map(Timestamp::as_second),
                        until: answers.iter().rev().find_map(|step| step.at).map(Timestamp::as_second),
                        steps: answers
                            .iter()
                            .map(|step| SessionStepView {
                                time_label: step.at.map(clock_label).unwrap_or_default(),
                                actions: step.actions.clone(),
                                tokens_label: token_label(step.kinds.total()),
                            })
                            .collect(),
                    }
                })
                .collect(),
            others: self
                .others
                .iter()
                .map(|(other, tokens, cost)| SessionOtherView {
                    id: other.id.0.clone(),
                    name: other.title.clone(),
                    running: other.running,
                    meta: format!("{} beurten · {}", other.turns, age_label(other.last_activity_at, now)),
                    tokens_label: token_label(*tokens),
                    cost_share_label: share_label(*cost, task_cost),
                })
                .collect(),
        }
    }

    /// Estimates what each part of the conversation used in `measure`: its tokens (about four characters each)
    /// times the steps that read it again before the next summary. The context of the first step is the fixed
    /// base that every step reads; what tools and the base do not explain is the conversation itself.
    fn fills_in(&self, measure: UsageMeasureEnum) -> Vec<(String, u64)> {
        let log = &self.log;
        let steps = log.steps.len();
        let main_amount: u64 = log
            .steps
            .iter()
            .map(|step| usage_amount(measure, &step.model, step.kinds))
            .sum();
        let agent_amount: u64 = log
            .agent_steps
            .iter()
            .map(|agent_step| usage_amount(measure, &agent_step.model, agent_step.kinds))
            .sum();
        let main_tokens: u64 = log.steps.iter().map(|step| step.kinds.total()).sum();
        let base_cost = log.base.saturating_mul(steps as u64);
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
        let fit = if explained > main_tokens {
            main_tokens as f64 / explained as f64
        } else {
            1.0
        };
        // A token read again costs what the context of the main answers costs per token.
        let context_tokens: u64 = log.steps.iter().map(|step| step.kinds.context()).sum();
        let context_amount: u64 = log
            .steps
            .iter()
            .map(|step| {
                usage_amount(
                    measure,
                    &step.model,
                    SessionTokenKindsEntity {
                        output: 0,
                        ..step.kinds
                    },
                )
            })
            .sum();
        let rate = fit * context_amount as f64 / context_tokens.max(1) as f64;
        let mut costs: Vec<(String, u64)> = tool_costs
            .into_iter()
            .map(|(family, cost)| (family.to_owned(), (cost as f64 * rate) as u64))
            .collect();
        costs.push((
            "Vaste basis: instructies, hulpmiddelen en regels".to_owned(),
            (base_cost as f64 * rate) as u64,
        ));
        let assigned: u64 = costs.iter().map(|(_, cost)| cost).sum();
        costs.push((
            "Gesprek: berichten, antwoorden en samenvattingen".to_owned(),
            main_amount.saturating_sub(assigned),
        ));
        costs.push(("Werk van subagents".to_owned(), agent_amount));
        costs.retain(|(_, cost)| *cost > 0);
        costs
    }

    fn servers_view(&self) -> SessionServersView {
        let size_label = |size: u64| {
            if size == 0 {
                "alleen namen".to_owned()
            } else {
                format!("≈ {}", token_label(size))
            }
        };
        let used = self.servers.iter().filter(|server| server.calls > 0).count();
        SessionServersView {
            used_label: format!("{used} van {} gebruikt", self.servers.len()),
            rows: self
                .servers
                .iter()
                .filter(|server| server.calls > 0 || server.used_elsewhere > 0)
                .map(|server| SessionServerView {
                    name: server.name.clone(),
                    size_label: size_label(server.size),
                    status_label: if server.calls > 0 {
                        format!("gebruikt · {}×", server.calls)
                    } else {
                        format!(
                            "niet gebruikt · wel in {} van {}",
                            server.used_elsewhere, server.loaded_elsewhere
                        )
                    },
                    used: server.calls > 0,
                })
                .collect(),
            idle: self
                .servers
                .iter()
                .filter(|server| server.calls == 0 && server.used_elsewhere == 0)
                .map(|server| server.name.clone())
                .collect(),
            idle_label: format!(
                "Ook in je laatste {} andere sessies niet gebruikt",
                self.recent_sessions
            ),
        }
    }

    /// The tokens of the stretch shown, Claude's and the sub-agents', in slices of equal time.
    fn timeline(&self) -> Option<SessionTimelineView> {
        const SLICES: usize = 48;
        let (start, end) = self.range;
        let span = end.duration_since(start).as_secs_f64();
        if span <= 0.0 {
            return None;
        }
        let mut slices = [0_u64; SLICES];
        let moments = self
            .log
            .steps
            .iter()
            .filter_map(|step| step.at.map(|at| (at, step.kinds.total())))
            .chain(
                self.log
                    .agent_steps
                    .iter()
                    .filter_map(|agent_step| agent_step.at.map(|at| (at, agent_step.kinds.total()))),
            );
        for (at, tokens) in moments {
            let share = at.duration_since(start).as_secs_f64() / span;
            if (0.0..=1.0).contains(&share) {
                slices[((share * SLICES as f64) as usize).min(SLICES - 1)] += tokens;
            }
        }
        let busiest = slices.iter().copied().max().unwrap_or(0).max(1);
        let slice_secs = span / SLICES as f64;
        Some(SessionTimelineView {
            start: start.as_second(),
            end: end.as_second(),
            start_label: moment_label(start),
            end_label: moment_label(end),
            bars: slices
                .iter()
                .enumerate()
                .map(|(index, tokens)| {
                    let from = start
                        .checked_add(SignedDuration::from_secs_f64(slice_secs * index as f64))
                        .unwrap_or(start);
                    SessionTimelineBarView {
                        x: index as f64 / SLICES as f64 * 100.0,
                        width: 100.0 / SLICES as f64,
                        height: *tokens as f64 / busiest as f64 * 100.0,
                        tokens: *tokens,
                        label: format!("{} · {}", clock_label(from), token_label(*tokens)),
                    }
                })
                .collect(),
        })
    }

    /// What the context held at the first step, at its largest and at the last step: the fixed base split into
    /// the parts the logs show, and the conversation split by the tools whose results were still in it.
    fn context(&self) -> Vec<SessionContextMomentView> {
        let log = &self.log;
        let Some(last) = log.steps.len().checked_sub(1) else {
            return Vec::new();
        };
        let peak = log
            .steps
            .iter()
            .enumerate()
            .max_by_key(|(_, step)| step.kinds.context())
            .map_or(last, |(index, _)| index);
        let base = log.base;
        let parts = log.base_parts;
        let measured_parts = [
            ("MCP-servers", parts.mcp / 4),
            ("Regels: CLAUDE.md en rules", parts.rules / 4),
            ("Skills", parts.skills / 4),
            ("Geheugen", parts.memory / 4),
        ];
        let measured: u64 = measured_parts.iter().map(|(_, size)| size).sum();
        let base_fit = if measured > base {
            base as f64 / measured as f64
        } else {
            1.0
        };
        let alive = |fill: &SessionFillEntity, step: usize| {
            fill.step <= step
                && !log
                    .compactions
                    .iter()
                    .any(|compaction| *compaction > fill.step && *compaction <= step)
        };
        [("Stap 1", 0), ("Piek", peak), ("Laatste", last)]
            .into_iter()
            .map(|(name, step)| {
                let size = log.steps[step].kinds.context().max(base);
                let mut layers: Vec<(&'static str, String, u64, bool)> = Vec::new();
                let measured_fit: u64 = measured_parts
                    .iter()
                    .map(|(_, part)| (*part as f64 * base_fit) as u64)
                    .sum();
                layers.push((
                    "Vaste basis",
                    "Claude Code zelf en hulpmiddelen".to_owned(),
                    base.saturating_sub(measured_fit),
                    true,
                ));
                for (part, part_size) in measured_parts {
                    layers.push((
                        "Vaste basis",
                        part.to_owned(),
                        (part_size as f64 * base_fit) as u64,
                        false,
                    ));
                }
                let in_context: Vec<&SessionFillEntity> = log.fills.iter().filter(|fill| alive(fill, step)).collect();
                let room = size.saturating_sub(base);
                let filled: u64 = in_context.iter().map(|fill| fill.characters / 4).sum();
                let fill_fit = if filled > room {
                    room as f64 / filled as f64
                } else {
                    1.0
                };
                let mut families: std::collections::BTreeMap<&'static str, u64> = std::collections::BTreeMap::new();
                for fill in &in_context {
                    *families.entry(fill.family).or_default() += (fill.characters as f64 / 4.0 * fill_fit) as u64;
                }
                let mut families: Vec<(&'static str, u64)> = families.into_iter().collect();
                families.sort_by_key(|(_, family_size)| std::cmp::Reverse(*family_size));
                let tools: u64 = families.iter().map(|(_, family_size)| family_size).sum();
                for (family, family_size) in families {
                    layers.push(("Gesprek", family.to_owned(), family_size, false));
                }
                layers.push((
                    "Gesprek",
                    "Berichten, antwoorden en samenvattingen".to_owned(),
                    room.saturating_sub(tools),
                    false,
                ));
                layers.retain(|(_, _, layer_size, _)| *layer_size > 0);

                let mut pieces = in_context.clone();
                pieces.sort_by_key(|fill| std::cmp::Reverse(fill.characters));
                pieces.truncate(6);
                SessionContextMomentView {
                    name,
                    step_label: format!("stap {} · {}", format_count(step as u64 + 1), token_label(size)),
                    layers: layers
                        .into_iter()
                        .enumerate()
                        .map(
                            |(index, (group, layer_name, layer_size, estimated))| SessionContextLayerView {
                                group,
                                name: layer_name,
                                size_label: format!("≈ {}", token_label(layer_size)),
                                width: layer_size as f64 / size.max(1) as f64 * 100.0,
                                tone: index % 5,
                                estimated,
                            },
                        )
                        .collect(),
                    pieces: pieces
                        .into_iter()
                        .map(|fill| {
                            let stays_until = log
                                .compactions
                                .iter()
                                .copied()
                                .find(|compaction| *compaction > fill.step)
                                .unwrap_or(log.steps.len());
                            let mut flags = Vec::new();
                            let read_again = in_context
                                .iter()
                                .filter(|other| other.label == fill.label && other.label.starts_with("Read"))
                                .count();
                            if read_again > 1 {
                                flags.push(format!("{read_again}× gelezen"));
                            }
                            if fill.family == "Schermafbeeldingen" {
                                flags.push("schermafbeelding".to_owned());
                            }
                            SessionContextPieceView {
                                label: fill.label.clone(),
                                size_label: format!("≈ {}", token_label(fill.characters / 4)),
                                stay_label: format!(
                                    "stap {} · {} stappen mee",
                                    format_count(fill.step as u64 + 1),
                                    format_count(stays_until.saturating_sub(fill.step) as u64)
                                ),
                                flags,
                            }
                        })
                        .collect(),
                }
            })
            .collect()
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
