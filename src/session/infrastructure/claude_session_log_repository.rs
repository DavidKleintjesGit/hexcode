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
    SessionEntity, SessionFillEntity, SessionLogEntity, SessionPromptEntity, SessionStepEntity, SessionTokenKindsEntity,
};
use crate::session::repositories::SessionLogRepository;

/// Reads a session's logs under `~/.claude/projects`, its sub-agents included.
pub struct ClaudeSessionLogRepository {
    projects: PathBuf,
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
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(default)]
struct LogUsage {
    input_tokens: u64,
    output_tokens: u64,
    cache_creation_input_tokens: u64,
    cache_read_input_tokens: u64,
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
            let modified = tokio::fs::metadata(&main_log).await?.modified()?;
            dated_logs.push((modified, main_log));
        }
        dated_logs.sort();
        let main_logs: Vec<PathBuf> = dated_logs.into_iter().map(|(_, main_log)| main_log).collect();
        tokio::task::spawn_blocking(move || read_session(&main_logs, &agent_logs))
            .await
            .map_err(|error| laravel::Error::msg(error.to_string()))?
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
            let Some(message) = log_line.message else {
                return;
            };
            match (log_line.kind.as_str(), message.usage) {
                ("assistant", Some(usage)) => {
                    if let LogContent::Blocks(blocks) = &message.content {
                        for block in blocks.iter().filter(|block| block.kind == "tool_use") {
                            if let (Some(id), Some(name)) = (&block.id, &block.name) {
                                tool_names.insert(id.clone(), name.clone());
                            }
                        }
                    }
                    let step = SessionStepEntity {
                        at: log_line.timestamp,
                        model: message.model.unwrap_or_default(),
                        kinds: kinds_of(usage),
                        prompt: session_log.prompts.len().checked_sub(1),
                    };
                    let id = message.id.unwrap_or_default();
                    if let Some(&index) = step_index.get(&id) {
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
        let mut answers: HashMap<String, LogUsage> = HashMap::new();
        read_lines(log_path, |line, _| {
            if let Ok(LogLine {
                message:
                    Some(LogMessage {
                        id: Some(id),
                        usage: Some(usage),
                        ..
                    }),
                ..
            }) = serde_json::from_slice::<LogLine>(line)
            {
                answers.insert(id, usage);
            }
        })?;
        for usage in answers.into_values() {
            session_log.agent_kinds.add(kinds_of(usage));
        }
    }
    Ok(session_log)
}

fn kinds_of(usage: LogUsage) -> SessionTokenKindsEntity {
    SessionTokenKindsEntity {
        input: usage.input_tokens,
        output: usage.output_tokens,
        cache_write: usage.cache_creation_input_tokens,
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
        text: text.chars().take(160).collect::<String>().replace('\n', " "),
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
