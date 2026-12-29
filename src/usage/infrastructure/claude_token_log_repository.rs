use std::collections::{HashMap, HashSet};
use std::io::{BufRead, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use async_trait::async_trait;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::time::Timestamp;
use serde::Deserialize;
use tokio::sync::{Mutex, Semaphore};
use tokio::task::JoinSet;

use crate::config::services::Sources;
use crate::disk::{files_in, folders_in};
use crate::session::entities::SessionTokenKindsEntity;
use crate::usage::entities::{
    SessionOpeningEntity, SessionOpeningEntityCollection, TokenRecordEntity, TokenRecordEntityCollection,
};
use crate::usage::repositories::TokenLogRepository;

/// Reads the session logs Claude Code writes under `~/.claude/projects`, sub-agents included.
pub struct ClaudeTokenLogRepository {
    projects: PathBuf,
    parsed: Arc<Mutex<HashMap<PathBuf, ParsedLog>>>,
    /// The logs a read is busy with, so a second read leaves them to it.
    in_flight: Arc<std::sync::Mutex<HashSet<PathBuf>>>,
    /// Set once every log of the last [`FIRST_READ_DAYS`] days has been read.
    read_once: Arc<AtomicBool>,
    /// Set when that first read has started.
    reading: Arc<AtomicBool>,
}

/// How far back the first read in the background reaches.
const FIRST_READ_DAYS: i64 = 60;

/// What is known of one log: logs only grow, so a later read continues at `read_to`.
#[derive(Clone, Default)]
struct ParsedLog {
    read_to: u64,
    answers: HashMap<String, TokenRecordEntity>,
    /// How the session began; `None` for a sub-agent's log or one without answers.
    opening: Option<SessionOpeningEntity>,
    /// The MCP servers announced before the first answer, with the characters of their instructions.
    servers: std::collections::BTreeMap<String, u64>,
    server_names: std::collections::BTreeMap<String, String>,
    /// The MCP servers called before the opening was known.
    servers_used: std::collections::BTreeMap<String, usize>,
}

/// The parts of a line that say which MCP servers a session had and which it called.
#[derive(Deserialize, Default)]
#[serde(default)]
struct ServerLine {
    attachment: Option<ServerAttachment>,
    message: Option<ServerMessage>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct ServerAttachment {
    #[serde(rename = "type")]
    kind: String,
    added_names: Vec<String>,
    added_blocks: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ServerMessage {
    content: ServerContent,
}

/// A message's content: blocks, or a plain text whose words are not read.
#[derive(Deserialize)]
#[serde(untagged)]
enum ServerContent {
    Blocks(Vec<ServerBlock>),
    Text(serde::de::IgnoredAny),
}

impl Default for ServerContent {
    fn default() -> Self {
        Self::Blocks(Vec::new())
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ServerBlock {
    name: Option<String>,
}

/// The server of an MCP tool name, as `claude-in-chrome` for `mcp__claude-in-chrome__navigate`.
fn server_of(tool: &str) -> Option<&str> {
    tool.strip_prefix("mcp__")?.split_once("__").map(|(server, _)| server)
}

#[singleton(as = dyn TokenLogRepository)]
async fn claude_token_log_repository(sources: Section<Sources>) -> laravel::Result<ClaudeTokenLogRepository> {
    let home = sources
        .claude_home
        .as_ref()
        .filter(|path| !path.is_empty())
        .map_or_else(
            || std::env::home_dir().unwrap_or_default().join(".claude"),
            PathBuf::from,
        );
    Ok(ClaudeTokenLogRepository {
        projects: home.join("projects"),
        parsed: Arc::new(Mutex::new(HashMap::new())),
        in_flight: Arc::new(std::sync::Mutex::new(HashSet::new())),
        read_once: Arc::new(AtomicBool::new(false)),
        reading: Arc::new(AtomicBool::new(false)),
    })
}

/// How long a page waits for the logs; a longer read goes on in the background and a later page gets its result.
const WAIT_FOR_READ: std::time::Duration = std::time::Duration::from_secs(5);

/// How many logs are read at once, leaving the disk to the rest of Hexcode.
const READERS: usize = 4;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LogLine {
    timestamp: Timestamp,
    session_id: Option<String>,
    cwd: Option<PathBuf>,
    git_branch: Option<String>,
    message: LogMessage,
}

#[derive(Deserialize)]
struct LogMessage {
    id: String,
    model: String,
    usage: LogUsage,
}

#[derive(Deserialize)]
#[serde(default)]
#[derive(Default)]
struct LogUsage {
    input_tokens: u64,
    output_tokens: u64,
    cache_creation_input_tokens: u64,
    cache_read_input_tokens: u64,
    cache_creation: LogCacheCreation,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LogCacheCreation {
    ephemeral_1h_input_tokens: u64,
}

#[async_trait]
impl TokenLogRepository for ClaudeTokenLogRepository {
    async fn ready(&self) -> bool {
        if self.read_once.load(Ordering::Acquire) {
            return true;
        }
        if !self.reading.swap(true, Ordering::AcqRel) {
            let projects = self.projects.clone();
            let parsed = self.parsed.clone();
            let in_flight = self.in_flight.clone();
            let read_once = self.read_once.clone();
            let reading = self.reading.clone();
            let since = laravel::now()
                .timestamp()
                .checked_sub(laravel::time::SignedDuration::from_hours(24 * FIRST_READ_DAYS))
                .unwrap_or_else(|_| laravel::now().timestamp());
            tokio::spawn(async move {
                match read_changed_logs(&projects, parsed, in_flight, since, None).await {
                    Ok(()) => read_once.store(true, Ordering::Release),
                    Err(error) => {
                        tracing::warn!(error = %error, "reading the Claude Code logs failed");
                        reading.store(false, Ordering::Release);
                    }
                }
            });
        }
        false
    }

    async fn since(&self, since: Timestamp) -> laravel::Result<TokenRecordEntityCollection> {
        read_changed_logs(
            &self.projects,
            self.parsed.clone(),
            self.in_flight.clone(),
            since,
            Some(WAIT_FOR_READ),
        )
        .await?;
        let parsed = self.parsed.lock().await;
        let records: Vec<TokenRecordEntity> = parsed
            .values()
            .flat_map(|parsed_log| parsed_log.answers.values())
            .filter(|record| record.at >= since)
            .cloned()
            .collect();
        Ok(TokenRecordEntityCollection(records))
    }

    async fn openings_since(&self, since: Timestamp) -> laravel::Result<SessionOpeningEntityCollection> {
        read_changed_logs(
            &self.projects,
            self.parsed.clone(),
            self.in_flight.clone(),
            since,
            Some(WAIT_FOR_READ),
        )
        .await?;
        let parsed = self.parsed.lock().await;
        Ok(SessionOpeningEntityCollection(
            parsed
                .values()
                .filter_map(|parsed_log| parsed_log.opening.clone())
                .filter(|opening| opening.at >= since)
                .collect(),
        ))
    }
}

/// Reads what was added to every log under `projects` changed since `since`, waiting at most `wait` for it.
async fn read_changed_logs(
    projects: &Path,
    parsed: Arc<Mutex<HashMap<PathBuf, ParsedLog>>>,
    in_flight: Arc<std::sync::Mutex<HashSet<PathBuf>>>,
    since: Timestamp,
    wait: Option<std::time::Duration>,
) -> laravel::Result<()> {
    let since_time =
        SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(u64::try_from(since.as_second()).unwrap_or(0));
    let projects = projects.to_path_buf();
    // Finding and reading the logs run on their own task, so they go on and keep what they read after the page
    // stops waiting.
    let reading = tokio::spawn(async move {
        let mut log_paths = Vec::new();
        let mut folders = folders_in(&projects).await?;
        while let Some(folder) = folders.pop() {
            folders.extend(folders_in(&folder).await?);
            log_paths.extend(
                files_in(&folder)
                    .await?
                    .into_iter()
                    .filter(|path| path.extension().is_some_and(|extension| extension == "jsonl")),
            );
        }
        read_new_lines(parsed, in_flight, log_paths, since_time).await
    });
    let read = match wait {
        Some(wait) => match tokio::time::timeout(wait, reading).await {
            Ok(read) => read,
            Err(_) => return Ok(()),
        },
        None => reading.await,
    };
    read.map_err(|error| laravel::Error::msg(error.to_string()))?
}

/// Reads what was added to every log changed since `since_time`, at most [`READERS`] logs at once.
///
/// Each log is read from a copy of what is known of it, so pages keep the known part while the read runs.
async fn read_new_lines(
    parsed: Arc<Mutex<HashMap<PathBuf, ParsedLog>>>,
    in_flight: Arc<std::sync::Mutex<HashSet<PathBuf>>>,
    log_paths: Vec<PathBuf>,
    since_time: SystemTime,
) -> laravel::Result<()> {
    let mut to_read = Vec::new();
    for log_path in log_paths {
        let metadata = tokio::fs::metadata(&log_path).await?;
        if metadata.modified()? < since_time {
            continue;
        }
        let known_to = parsed
            .lock()
            .await
            .get(&log_path)
            .map_or(0, |parsed_log| parsed_log.read_to);
        if metadata.len() == known_to {
            continue;
        }
        let claimed = in_flight.lock().is_ok_and(|mut busy| busy.insert(log_path.clone()));
        if !claimed {
            continue;
        }
        let mut parsed_log = parsed.lock().await.get(&log_path).cloned().unwrap_or_default();
        if metadata.len() < parsed_log.read_to {
            parsed_log = ParsedLog::default();
        }
        to_read.push((log_path, parsed_log));
    }

    let mut reads = JoinSet::new();
    let readers = Arc::new(Semaphore::new(READERS));
    for (log_path, parsed_log) in to_read {
        let readers = readers.clone();
        reads.spawn(async move {
            let _reader = readers.acquire_owned().await;
            tokio::task::spawn_blocking(move || {
                let parsed_log = read_log(&log_path, parsed_log);
                (log_path, parsed_log)
            })
            .await
        });
    }
    let mut failure = None;
    while let Some(read) = reads.join_next().await {
        let (log_path, parsed_log) = match read {
            Ok(Ok(read)) => read,
            Ok(Err(error)) => {
                failure = Some(laravel::Error::msg(error.to_string()));
                continue;
            }
            Err(error) => {
                failure = Some(laravel::Error::msg(error.to_string()));
                continue;
            }
        };
        if let Ok(mut busy) = in_flight.lock() {
            busy.remove(&log_path);
        }
        match parsed_log {
            Ok(parsed_log) => {
                parsed.lock().await.insert(log_path, parsed_log);
            }
            Err(error) => failure = Some(error),
        }
    }
    failure.map_or(Ok(()), Err)
}

/// Notes the MCP servers a line announces before the first answer, and the servers whose tools it calls.
fn read_servers(line: &[u8], parsed_log: &mut ParsedLog) {
    let Ok(server_line) = serde_json::from_slice::<ServerLine>(line) else {
        return;
    };
    if let Some(attachment) = server_line.attachment.filter(|_| parsed_log.opening.is_none()) {
        match attachment.kind.as_str() {
            "mcp_instructions_delta" => {
                for (name, block) in attachment.added_names.iter().zip(&attachment.added_blocks) {
                    // Tool names write the server as `plugin_atlassian_atlassian` where its instructions say
                    // `plugin:atlassian:atlassian`.
                    let name: String = name
                        .chars()
                        .map(|character| {
                            if character.is_ascii_alphanumeric() || character == '-' {
                                character
                            } else {
                                '_'
                            }
                        })
                        .collect();
                    *parsed_log.servers.entry(name.clone()).or_default() += block.len() as u64;
                    if let Some(own_name) = block
                        .split_once("This connector is named \"")
                        .and_then(|(_, rest)| rest.split_once('"'))
                        .map(|(own_name, _)| own_name)
                    {
                        parsed_log.server_names.insert(name.clone(), own_name.to_owned());
                    }
                }
            }
            "deferred_tools_delta" => {
                for server in attachment.added_names.iter().filter_map(|tool| server_of(tool)) {
                    parsed_log.servers.entry(server.to_owned()).or_default();
                }
            }
            _ => {}
        }
    }
    if let Some(ServerMessage {
        content: ServerContent::Blocks(blocks),
    }) = server_line.message
    {
        let used = match parsed_log.opening.as_mut() {
            Some(opening) => &mut opening.servers_used,
            None => &mut parsed_log.servers_used,
        };
        for server in blocks
            .iter()
            .filter_map(|block| block.name.as_deref().and_then(server_of))
        {
            *used.entry(server.to_owned()).or_default() += 1;
        }
    }
}

/// Reads the lines added to a log since `read_to`, keeping the last logged state of every answer; a streamed
/// answer is logged more than once under one id. A line still being written is left for the next read.
fn read_log(log_path: &Path, mut parsed_log: ParsedLog) -> laravel::Result<ParsedLog> {
    let mut file = std::fs::File::open(log_path)?;
    file.seek(SeekFrom::Start(parsed_log.read_to))?;
    let mut reader = std::io::BufReader::with_capacity(1 << 20, file);
    let mut line = Vec::new();
    loop {
        line.clear();
        let length = reader.read_until(b'\n', &mut line)?;
        if length == 0 || line.last() != Some(&b'\n') {
            break;
        }
        parsed_log.read_to += length as u64;
        let main_log = !log_path.components().any(|part| part.as_os_str() == "subagents");
        if main_log && line.windows(5).any(|window| window == b"mcp__" || window == b"\"mcp_") {
            read_servers(&line, &mut parsed_log);
        }
        if !line.windows(7).any(|window| window == b"\"usage\"") {
            continue;
        }
        let Ok(log_line) = serde_json::from_slice::<LogLine>(&line) else {
            continue;
        };
        let usage = log_line.message.usage;
        if main_log && parsed_log.opening.is_none() {
            parsed_log.opening = Some(SessionOpeningEntity {
                at: log_line.timestamp,
                session: log_line.session_id.clone(),
                folder: log_line.cwd.clone().unwrap_or_default(),
                base: usage.input_tokens + usage.cache_creation_input_tokens + usage.cache_read_input_tokens,
                servers: std::mem::take(&mut parsed_log.servers),
                servers_used: std::mem::take(&mut parsed_log.servers_used),
                server_names: std::mem::take(&mut parsed_log.server_names),
            });
        }
        parsed_log.answers.insert(
            log_line.message.id,
            TokenRecordEntity {
                at: log_line.timestamp,
                model: log_line.message.model,
                folder: log_line.cwd.unwrap_or_default(),
                session: log_line.session_id,
                branch: log_line.git_branch.filter(|branch| !branch.is_empty()),
                kinds: SessionTokenKindsEntity {
                    input: usage.input_tokens,
                    output: usage.output_tokens,
                    cache_write: usage.cache_creation_input_tokens,
                    cache_write_1h: usage.cache_creation.ephemeral_1h_input_tokens,
                    cache_read: usage.cache_read_input_tokens,
                },
            },
        );
    }
    Ok(parsed_log)
}
