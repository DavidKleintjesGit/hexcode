use std::collections::HashMap;
use std::io::{BufRead, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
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
use crate::usage::entities::{TokenRecordEntity, TokenRecordEntityCollection};
use crate::usage::repositories::TokenLogRepository;

/// Reads the session logs Claude Code writes under `~/.claude/projects`, sub-agents included.
pub struct ClaudeTokenLogRepository {
    projects: PathBuf,
    parsed: Arc<Mutex<HashMap<PathBuf, ParsedLog>>>,
}

/// What is known of one log: logs only grow, so a later read continues at `read_to`.
#[derive(Default)]
struct ParsedLog {
    read_to: u64,
    answers: HashMap<String, TokenRecordEntity>,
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
    })
}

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
    async fn since(&self, since: Timestamp) -> laravel::Result<TokenRecordEntityCollection> {
        let since_time =
            SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(u64::try_from(since.as_second()).unwrap_or(0));
        let mut log_paths = Vec::new();
        let mut folders = folders_in(&self.projects).await?;
        while let Some(folder) = folders.pop() {
            folders.extend(folders_in(&folder).await?);
            log_paths.extend(
                files_in(&folder)
                    .await?
                    .into_iter()
                    .filter(|path| path.extension().is_some_and(|extension| extension == "jsonl")),
            );
        }

        // A request that times out drops its future; the reading runs on its own task, so what it read is kept.
        tokio::spawn(read_new_lines(self.parsed.clone(), log_paths, since_time))
            .await
            .map_err(|error| laravel::Error::msg(error.to_string()))??;

        let parsed = self.parsed.lock().await;
        let records = parsed
            .values()
            .flat_map(|parsed_log| parsed_log.answers.values())
            .filter(|record| record.at >= since)
            .cloned()
            .collect();
        Ok(TokenRecordEntityCollection(records))
    }
}

/// Reads what was added to every log changed since `since_time`, at most [`READERS`] logs at once.
async fn read_new_lines(
    parsed: Arc<Mutex<HashMap<PathBuf, ParsedLog>>>,
    log_paths: Vec<PathBuf>,
    since_time: SystemTime,
) -> laravel::Result<()> {
    let mut parsed = parsed.lock().await;
    let mut reads = JoinSet::new();
    let readers = Arc::new(Semaphore::new(READERS));
    for log_path in log_paths {
        let metadata = tokio::fs::metadata(&log_path).await?;
        if metadata.modified()? < since_time {
            continue;
        }
        let mut parsed_log = parsed.remove(&log_path).unwrap_or_default();
        if metadata.len() < parsed_log.read_to {
            parsed_log = ParsedLog::default();
        }
        if metadata.len() == parsed_log.read_to {
            parsed.insert(log_path, parsed_log);
            continue;
        }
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
    while let Some(read) = reads.join_next().await {
        let (log_path, parsed_log) = read
            .map_err(|error| laravel::Error::msg(error.to_string()))?
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        parsed.insert(log_path, parsed_log?);
    }
    Ok(())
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
        if !line.windows(7).any(|window| window == b"\"usage\"") {
            continue;
        }
        let Ok(log_line) = serde_json::from_slice::<LogLine>(&line) else {
            continue;
        };
        let usage = log_line.message.usage;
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
