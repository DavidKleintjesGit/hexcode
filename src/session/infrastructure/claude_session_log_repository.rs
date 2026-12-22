use std::collections::HashMap;
use std::io::BufRead;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::time::Timestamp;
use serde::Deserialize;

use crate::config::services::Sources;
use crate::disk::{files_in, folders_in};
use crate::session::entities::{
    SessionAgentStepEntity, SessionEntity, SessionFillEntity, SessionLogEntity, SessionPromptEntity, SessionStepEntity,
    SessionTokenKindsEntity,
};
use crate::session::repositories::SessionLogRepository;

/// The size and last change of every log a session read was made from.
type LogSignature = Vec<(PathBuf, u64, std::time::SystemTime)>;

/// Reads a session's logs under `~/.claude/projects`, its sub-agents included. A read is kept until one of the
/// logs it came from changes.
pub struct ClaudeSessionLogRepository {
    projects: PathBuf,
    read: std::sync::Mutex<HashMap<String, (LogSignature, SessionLogEntity)>>,
}

#[singleton(as = dyn SessionLogRepository)]
async fn claude_session_log_repository(sources: Section<Sources>) -> laravel::Result<ClaudeSessionLogRepository> {
    let home = sources
        .claude_home
        .as_ref()
        .filter(|path| !path.is_empty())
        .map_or_else(
            || std::env::home_dir().unwrap_or_default().join(".claude"),
            PathBuf::from,
        );
    Ok(ClaudeSessionLogRepository {
        projects: home.join("projects"),
        read: std::sync::Mutex::new(HashMap::new()),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LogLine {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    subtype: Option<String>,
    timestamp: Option<Timestamp>,
    #[serde(default)]
    is_meta: bool,
    #[serde(default)]
    is_compact_summary: bool,
    message: Option<LogMessage>,
    attachment: Option<LogAttachment>,
}

/// What Claude Code adds to the context besides the conversation: rules, memory, skills and server instructions.
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct LogAttachment {
    #[serde(rename = "type")]
    kind: String,
    files: Vec<LogInstructionFile>,
    content: Option<String>,
    added_blocks: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LogInstructionFile {
    path: String,
    content: String,
}

#[derive(Deserialize)]
struct LogMessage {
    id: Option<String>,
    model: Option<String>,
    #[serde(default)]
    content: LogContent,
    usage: Option<LogUsage>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum LogContent {
    Text(String),
    Blocks(Vec<LogBlock>),
}

impl Default for LogContent {
    fn default() -> Self {
        Self::Blocks(Vec::new())
    }
}

#[derive(Deserialize)]
struct LogBlock {
    #[serde(rename = "type", default)]
    kind: String,
    text: Option<String>,
    id: Option<String>,
    name: Option<String>,
    tool_use_id: Option<String>,
    input: Option<serde_json::Value>,
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(default)]
struct LogUsage {
    input_tokens: u64,
    output_tokens: u64,
    cache_creation_input_tokens: u64,
    cache_read_input_tokens: u64,
    cache_creation: LogCacheCreation,
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(default)]
struct LogCacheCreation {
    ephemeral_1h_input_tokens: u64,
}

#[async_trait]
impl SessionLogRepository for ClaudeSessionLogRepository {
    async fn get_by_session(&self, session_entity: &SessionEntity) -> laravel::Result<SessionLogEntity> {
        let mut main_logs = Vec::new();
        let mut agent_logs = Vec::new();
        for folder in folders_in(&self.projects).await? {
            for cli_id in &session_entity.cli_session_ids {
                let main_log = folder.join(format!("{cli_id}.jsonl"));
                if tokio::fs::try_exists(&main_log).await.unwrap_or(false) {
                    main_logs.push(main_log);
                }
                let agents = folder.join(cli_id).join("subagents");
                if tokio::fs::try_exists(&agents).await.unwrap_or(false) {
                    agent_logs.extend(
                        files_in(&agents)
                            .await?
                            .into_iter()
                            .filter(|path| path.extension().is_some_and(|extension| extension == "jsonl")),
                    );
                }
            }
        }
        // A continued session writes a new log; reading them oldest first keeps the steps in order.
        let mut dated_logs = Vec::new();
        for main_log in main_logs {
            let metadata = tokio::fs::metadata(&main_log).await?;
            dated_logs.push((metadata.modified()?, metadata.len(), main_log));
        }
        dated_logs.sort();
        let mut signature: LogSignature = dated_logs
            .iter()
            .map(|(modified, length, main_log)| (main_log.clone(), *length, *modified))
            .collect();
        for agent_log in &agent_logs {
            let metadata = tokio::fs::metadata(agent_log).await?;
            signature.push((agent_log.clone(), metadata.len(), metadata.modified()?));
        }
        let key = session_entity.id.0.clone();
        if let Ok(read) = self.read.lock()
            && let Some((known, session_log)) = read.get(&key)
            && *known == signature
        {
            return Ok(session_log.clone());
        }
        let main_logs: Vec<PathBuf> = dated_logs.into_iter().map(|(_, _, main_log)| main_log).collect();
        let session_log = tokio::task::spawn_blocking(move || read_session(&main_logs, &agent_logs))
            .await
            .map_err(|error| laravel::Error::msg(error.to_string()))??;
        if let Ok(mut read) = self.read.lock() {
            read.insert(key, (signature, session_log.clone()));
        }
        Ok(session_log)
    }
}

/// The tool family a result is counted under, from the name of the tool that asked for it.
fn tool_family(name: &str, image: bool) -> &'static str {
    if image {
        "Schermafbeeldingen"
    } else if name.contains("claude-in-chrome") || name.contains("Claude_Browser") {
        "Browser: pagina’s en acties"
    } else if matches!(name, "Bash" | "PowerShell") || name.contains("terminal") {
        "Terminal-uitvoer"
    } else if matches!(name, "Read" | "Grep" | "Glob") {
        "Gelezen bestanden"
    } else if matches!(name, "Edit" | "Write" | "NotebookEdit") {
        "Bewerkte bestanden"
    } else if matches!(name, "Agent" | "Task") {
        "Antwoorden van subagents"
    } else {
        "Overige hulpmiddelen"
    }
}

fn read_session(main_logs: &[PathBuf], agent_logs: &[PathBuf]) -> laravel::Result<SessionLogEntity> {
    let mut session_log = SessionLogEntity::default();
    let mut step_index: HashMap<String, usize> = HashMap::new();
    let mut tool_names: HashMap<String, String> = HashMap::new();
    let mut tool_labels: HashMap<String, String> = HashMap::new();
    for log_path in main_logs {
        read_lines(log_path, |line, length| {
            let Ok(log_line) = serde_json::from_slice::<LogLine>(line) else {
                return;
            };
            if log_line.is_compact_summary
                || (log_line.kind == "system" && log_line.subtype.as_deref() == Some("compact_boundary"))
            {
                if session_log.compactions.last() != Some(&session_log.steps.len()) {
                    session_log.compactions.push(session_log.steps.len());
                }
                return;
            }
            // What is attached before the first answer is part of the fixed base every answer reads.
            if let Some(attachment) = log_line.attachment.filter(|_| session_log.steps.is_empty()) {
                let parts = &mut session_log.base_parts;
                match attachment.kind.as_str() {
                    "instructions" => {
                        for file in attachment.files {
                            let size = file.content.len() as u64;
                            if file.path.to_lowercase().contains("memory") {
                                parts.memory += size;
                            } else {
                                parts.rules += size;
                            }
                        }
                    }
                    "skill_listing" => parts.skills += attachment.content.map_or(0, |content| content.len() as u64),
                    "mcp_instructions_delta" => {
                        parts.mcp += attachment
                            .added_blocks
                            .iter()
                            .map(|block| block.len() as u64)
                            .sum::<u64>();
                    }
                    _ => {}
                }
                return;
            }
            let Some(message) = log_line.message else {
                return;
            };
            match (log_line.kind.as_str(), message.usage) {
                ("assistant", Some(usage)) => {
                    let mut actions = Vec::new();
                    if let LogContent::Blocks(blocks) = &message.content {
                        for block in blocks.iter().filter(|block| block.kind == "tool_use") {
                            if let (Some(id), Some(name)) = (&block.id, &block.name)
                                && tool_names.insert(id.clone(), name.clone()).is_none()
                            {
                                let label = action_label(name, block.input.as_ref());
                                tool_labels.insert(id.clone(), label.clone());
                                actions.push(label);
                            }
                        }
                    }
                    let mut step = SessionStepEntity {
                        at: log_line.timestamp,
                        model: message.model.unwrap_or_default(),
                        kinds: kinds_of(usage),
                        prompt: session_log.prompts.len().checked_sub(1),
                        actions,
                    };
                    // A streamed answer is logged once per content block; the last line carries the final usage.
                    let id = message.id.unwrap_or_default();
                    if let Some(&index) = step_index.get(&id) {
                        let earlier = std::mem::take(&mut session_log.steps[index].actions);
                        step.actions = earlier.into_iter().chain(step.actions).collect();
                        session_log.steps[index] = step;
                    } else {
                        step_index.insert(id, session_log.steps.len());
                        session_log.steps.push(step);
                    }
                }
                ("user", _) if !log_line.is_meta => match &message.content {
                    LogContent::Text(text) => push_prompt(&mut session_log, text, log_line.timestamp),
                    LogContent::Blocks(blocks) => {
                        let results: Vec<&LogBlock> =
                            blocks.iter().filter(|block| block.kind == "tool_result").collect();
                        if results.is_empty() {
                            if let Some(text) = blocks.iter().find_map(|block| block.text.as_deref()) {
                                push_prompt(&mut session_log, text, log_line.timestamp);
                            }
                            return;
                        }
                        let image = line.windows(15).any(|window| window == b"\"type\":\"image\"");
                        let share = length as u64 / results.len() as u64;
                        for result in results {
                            let name = result
                                .tool_use_id
                                .as_ref()
                                .and_then(|id| tool_names.get(id))
                                .map_or("", String::as_str);
                            session_log.fills.push(SessionFillEntity {
                                family: tool_family(name, image),
                                label: result
                                    .tool_use_id
                                    .as_ref()
                                    .and_then(|id| tool_labels.get(id))
                                    .cloned()
                                    .unwrap_or_else(|| name.to_owned()),
                                characters: share,
                                step: session_log.steps.len(),
                            });
                        }
                    }
                },
                _ => {}
            }
        })?;
    }
    for log_path in agent_logs {
        let mut answers: HashMap<String, (Option<Timestamp>, String, LogUsage)> = HashMap::new();
        read_lines(log_path, |line, _| {
            if let Ok(LogLine {
                timestamp,
                message:
                    Some(LogMessage {
                        id: Some(id),
                        model,
                        usage: Some(usage),
                        ..
                    }),
                ..
            }) = serde_json::from_slice::<LogLine>(line)
            {
                answers.insert(id, (timestamp, model.unwrap_or_default(), usage));
            }
        })?;
        session_log
            .agent_steps
            .extend(answers.into_values().map(|(at, model, usage)| SessionAgentStepEntity {
                at,
                model,
                kinds: kinds_of(usage),
            }));
    }
    session_log.agent_steps.sort_by_key(|agent_step| agent_step.at);
    session_log.base = session_log.steps.first().map_or(0, |step| step.kinds.context());
    Ok(session_log)
}

/// What a tool call did, as people read it: `Bash · cargo build`, `Read · actions.rs`, `Browser · navigate`.
fn action_label(name: &str, input: Option<&serde_json::Value>) -> String {
    let tool = match name.rsplit_once("__") {
        Some((server, tool)) if server.contains("claude-in-chrome") || server.contains("Claude_Browser") => {
            format!("Browser · {tool}")
        }
        Some((_, tool)) => tool.to_owned(),
        None => name.to_owned(),
    };
    let text = |key: &str| {
        input
            .and_then(|input| input.get(key))
            .and_then(serde_json::Value::as_str)
    };
    let detail = text("command")
        .map(|command| command.lines().next().unwrap_or_default().to_owned())
        .or_else(|| {
            text("file_path").map(|file| {
                Path::new(file)
                    .file_name()
                    .map_or_else(|| file.to_owned(), |name| name.to_string_lossy().into_owned())
            })
        })
        .or_else(|| text("pattern").map(str::to_owned))
        .or_else(|| text("url").map(str::to_owned))
        .or_else(|| text("description").map(str::to_owned))
        .or_else(|| text("action").map(str::to_owned))
        .or_else(|| text("query").map(str::to_owned));
    match detail {
        Some(detail) => {
            let detail: String = detail.chars().take(90).collect();
            format!("{tool} · {detail}")
        }
        None => tool,
    }
}

fn kinds_of(usage: LogUsage) -> SessionTokenKindsEntity {
    SessionTokenKindsEntity {
        input: usage.input_tokens,
        output: usage.output_tokens,
        cache_write: usage.cache_creation_input_tokens,
        cache_write_1h: usage.cache_creation.ephemeral_1h_input_tokens,
        cache_read: usage.cache_read_input_tokens,
    }
}

/// Keeps a message a person typed, leaving out what Claude Code wraps in tags, such as commands and reminders.
fn push_prompt(session_log: &mut SessionLogEntity, text: &str, at: Option<Timestamp>) {
    let text = text.trim();
    if text.is_empty() || text.starts_with('<') || text.starts_with("This session is being continued") {
        return;
    }
    session_log.prompts.push(SessionPromptEntity {
        text: text.to_owned(),
        at,
    });
}

/// Calls `on_line` with every complete line of a log and its length in bytes.
fn read_lines(log_path: &Path, mut on_line: impl FnMut(&[u8], usize)) -> laravel::Result<()> {
    let file = std::fs::File::open(log_path)?;
    let mut reader = std::io::BufReader::with_capacity(1 << 20, file);
    let mut line = Vec::new();
    loop {
        line.clear();
        let length = reader.read_until(b'\n', &mut line)?;
        if length == 0 || line.last() != Some(&b'\n') {
            return Ok(());
        }
        on_line(&line, length);
    }
}
