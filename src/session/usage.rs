use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufRead, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use laravel::config::Section;
use laravel::container::singleton;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, Semaphore};
use tokio::task::JoinSet;

use crate::config::services::Sources;
use crate::disk::{files_in, folders_in};
use crate::session::entities::{SessionEntityCollection, SessionTokenKindsEntity};

/// How many logs are read at once, leaving the disk to the rest of Hexcode.
const READERS: usize = 4;

/// How long a page waits for the logs; a longer read goes on in the background and a later page gets its result.
const WAIT_FOR_READ: std::time::Duration = std::time::Duration::from_secs(5);

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(default, rename_all(serialize = "camelCase"))]
pub struct Tokens {
    input_tokens: u64,
    output_tokens: u64,
    cache_creation_input_tokens: u64,
    cache_read_input_tokens: u64,
    #[serde(skip_serializing)]
    cache_creation: CacheCreation,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(default)]
struct CacheCreation {
    ephemeral_1h_input_tokens: u64,
}

impl Tokens {
    fn add(&mut self, other: Self) {
        self.input_tokens += other.input_tokens;
        self.output_tokens += other.output_tokens;
        self.cache_creation_input_tokens += other.cache_creation_input_tokens;
        self.cache_read_input_tokens += other.cache_read_input_tokens;
        self.cache_creation.ephemeral_1h_input_tokens += other.cache_creation.ephemeral_1h_input_tokens;
    }

    fn kinds(self) -> SessionTokenKindsEntity {
        SessionTokenKindsEntity {
            input: self.input_tokens,
            output: self.output_tokens,
            cache_write: self.cache_creation_input_tokens,
            cache_write_1h: self.cache_creation.ephemeral_1h_input_tokens,
            cache_read: self.cache_read_input_tokens,
        }
    }

    fn total(self) -> u64 {
        self.input_tokens + self.output_tokens + self.cache_creation_input_tokens + self.cache_read_input_tokens
    }
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionUsage {
    pub total: u64,
    pub week: u64,
    models: BTreeMap<String, Tokens>,
}

impl SessionUsage {
    /// The tokens of each model the session used, by kind.
    pub fn kinds_per_model(&self) -> impl Iterator<Item = (&str, SessionTokenKindsEntity)> {
        self.models
            .iter()
            .map(|(model, tokens)| (model.as_str(), tokens.kinds()))
    }
}

#[derive(Deserialize)]
struct LogEntry {
    message: LogMessage,
    timestamp: Option<Timestamp>,
}

#[derive(Deserialize)]
struct LogMessage {
    id: String,
    model: String,
    usage: Tokens,
}

/// What is known of one log: logs only grow, so a later read continues at `read_to`.
#[derive(Default)]
struct CachedLog {
    read_to: u64,
    entries: HashMap<String, LogEntry>,
}

pub struct ClaudeUsage {
    projects: PathBuf,
    cache: Arc<Mutex<HashMap<PathBuf, CachedLog>>>,
}

#[singleton]
async fn claude_usage(sources: Section<Sources>) -> laravel::Result<ClaudeUsage> {
    let home = sources
        .claude_home
        .as_ref()
        .filter(|path| !path.is_empty())
        .map_or_else(
            || std::env::home_dir().unwrap_or_default().join(".claude"),
            PathBuf::from,
        );
    Ok(ClaudeUsage {
        projects: home.join("projects"),
        cache: Arc::new(Mutex::new(HashMap::new())),
    })
}

impl ClaudeUsage {
    pub async fn for_sessions(&self, sessions: &SessionEntityCollection) -> BTreeMap<String, SessionUsage> {
        // Finding the logs takes the disk as well; a page answers without the usage when the disk is that busy.
        match tokio::time::timeout(WAIT_FOR_READ * 2, self.read(sessions)).await {
            Err(_) => BTreeMap::new(),
            Ok(Ok(usage)) => usage,
            Ok(Err(error)) => {
                tracing::warn!(%error, "Claude usage logs not read");
                BTreeMap::new()
            }
        }
    }

    async fn read(&self, sessions: &SessionEntityCollection) -> laravel::Result<BTreeMap<String, SessionUsage>> {
        if sessions.0.is_empty() {
            return Ok(BTreeMap::new());
        }
        let mut aliases = HashMap::new();
        for session in &sessions.0 {
            let id = session.id.0.as_str();
            aliases.insert(id, id);
            aliases.insert(id.strip_prefix("local_").unwrap_or(id), id);
            if let Some(cli) = session.cli_session_ids.first() {
                aliases.entry(cli.as_str()).or_insert(id);
            }
        }
        for session in &sessions.0 {
            for cli in &session.cli_session_ids {
                aliases.entry(cli.as_str()).or_insert(session.id.0.as_str());
            }
        }
        let now = laravel::now();
        let week_start = now
            .start_of_day()?
            .minus(i64::from(now.weekday().to_monday_zero_offset()).days())
            .timestamp();
        let mut paths = Vec::new();
        for folder in folders_in(&self.projects).await? {
            for path in files_in(&folder).await? {
                if path.extension().is_none_or(|extension| extension != "jsonl") {
                    continue;
                }
                if let Some(id) = path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .and_then(|stem| aliases.get(stem))
                {
                    paths.push((path, *id));
                }
            }
        }

        // The reading runs on its own task, so it goes on and keeps what it read after the page stops waiting.
        let log_paths = paths.iter().map(|(path, _)| path.clone()).collect();
        let reading = tokio::spawn(read_new_lines(self.cache.clone(), log_paths));
        if let Ok(read) = tokio::time::timeout(WAIT_FOR_READ, reading).await {
            read.map_err(|error| laravel::Error::msg(error.to_string()))??;
        }
        let Ok(cache) = self.cache.try_lock() else {
            return Ok(BTreeMap::new());
        };
        let mut results: BTreeMap<String, SessionUsage> = BTreeMap::new();
        let mut seen = HashSet::new();
        for (path, id) in paths {
            let result = results.entry(id.to_owned()).or_default();
            let Some(cached) = cache.get(&path) else {
                continue;
            };
            for entry in cached.entries.values() {
                if !seen.insert((id, entry.message.id.clone())) {
                    continue;
                }
                let tokens = entry.message.usage;
                result.total += tokens.total();
                if entry
                    .timestamp
                    .is_some_and(|timestamp| timestamp >= week_start && timestamp <= now.timestamp())
                {
                    result.week += tokens.total();
                }
                result
                    .models
                    .entry(entry.message.model.clone())
                    .or_default()
                    .add(tokens);
            }
        }
        Ok(results)
    }
}

/// Reads what was added to each log, at most [`READERS`] logs at once.
async fn read_new_lines(cache: Arc<Mutex<HashMap<PathBuf, CachedLog>>>, paths: Vec<PathBuf>) -> laravel::Result<()> {
    let mut cache = cache.lock().await;
    let mut reads = JoinSet::new();
    let readers = Arc::new(Semaphore::new(READERS));
    for path in &paths {
        let length = tokio::fs::metadata(path).await?.len();
        let mut cached = cache.remove(path).unwrap_or_default();
        if length < cached.read_to {
            cached = CachedLog::default();
        }
        if length == cached.read_to {
            cache.insert(path.clone(), cached);
            continue;
        }
        let path = path.clone();
        let readers = readers.clone();
        reads.spawn(async move {
            let _reader = readers.acquire_owned().await;
            tokio::task::spawn_blocking(move || {
                let cached = read_log(&path, cached);
                (path, cached)
            })
            .await
        });
    }
    while let Some(read) = reads.join_next().await {
        let (path, cached) = read
            .map_err(|error| laravel::Error::msg(error.to_string()))?
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        cache.insert(path, cached?);
    }
    Ok(())
}

/// Reads the lines added to a log since `read_to`; a line still being written is left for the next read.
fn read_log(path: &Path, mut cached: CachedLog) -> laravel::Result<CachedLog> {
    let mut file = std::fs::File::open(path)?;
    file.seek(SeekFrom::Start(cached.read_to))?;
    cached.read_to += parse_log(std::io::BufReader::with_capacity(1 << 20, file), &mut cached.entries)?;
    Ok(cached)
}

/// Keeps the last logged state of every message, as a streamed answer is logged more than once under one id.
/// Returns how many bytes of complete lines were read.
fn parse_log(mut reader: impl BufRead, messages: &mut HashMap<String, LogEntry>) -> laravel::Result<u64> {
    let mut read = 0;
    let mut line = Vec::new();
    loop {
        line.clear();
        let length = reader.read_until(b'\n', &mut line)?;
        if length == 0 || line.last() != Some(&b'\n') {
            return Ok(read);
        }
        read += length as u64;
        if !line.windows(7).any(|window| window == b"\"usage\"") {
            continue;
        }
        if let Ok(entry) = serde_json::from_slice::<LogEntry>(&line) {
            messages.insert(entry.message.id.clone(), entry);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_counts_the_last_snapshot_of_each_message() -> laravel::Result<()> {
        let log = r#"{"type":"user","message":{"content":"vraag"}}
{"message":{"id":"a","model":"sonnet","usage":{"input_tokens":10,"output_tokens":5,"cache_read_input_tokens":20,"cache_creation_input_tokens":30}}}
{"message":{"id":"b","model":"sonnet","usage":{"input_tokens":3,"output_tokens":7}}}
{"message":{"id":"a","model":"sonnet","usage":{"input_tokens":10,"output_tokens":12,"cache_read_input_tokens":20,"cache_creation_input_tokens":30}}}
{"unfinished":
"#;

        let mut records = HashMap::new();
        parse_log(log.as_bytes(), &mut records)?;

        assert_eq!(records.len(), 2);
        assert_eq!(
            records.values().map(|record| record.message.usage.total()).sum::<u64>(),
            82
        );
        Ok(())
    }
}
