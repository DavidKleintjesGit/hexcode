use crate::database::entities::DatabaseName;

/// What is known about a working copy's databases: its folder, the database names its settings hold, and the
/// codes its databases are named with, such as `csm_3642` for the branch `feature/CSM-3642`.
pub struct CopyDatabasesFactsObject {
    pub folder: String,
    pub names: Vec<DatabaseName>,
    pub codes: Vec<String>,
}

/// What is known about one database on a local server, and about the folders that may use it.
pub struct DatabaseOwnerFactsObject<'a> {
    pub name: &'a DatabaseName,
    /// Every database name a project's own folder names, its test databases included.
    pub project_names: &'a [DatabaseName],
    pub copies: &'a [CopyDatabasesFactsObject],
}

/// Whom a database belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DatabaseOwnerEnum {
    /// A project's own database or test database, or a parallel test copy of one.
    Project,
    /// The working copy in this folder names it or names it with its code.
    Copy { folder: String },
    /// A project database with a ticket code, such as `_ql_175`, whose working copy is gone.
    Ticket { code: String },
    /// A test database of no project and no working copy.
    LooseTest,
    /// Anything else, such as another application's database.
    Other,
}

/// Decides whom a database belongs to. A project's database always wins, so it is never offered for removal; a
/// database counts as a working copy's when its settings name it, or when its name is a database name followed
/// by the copy's code and only parallel-test suffixes such as `_3` or `_1_test_1`.
pub struct DatabaseOwnerPolicy;

impl DatabaseOwnerPolicy {
    pub fn decide(&self, facts: DatabaseOwnerFactsObject<'_>) -> DatabaseOwnerEnum {
        let name = facts.name.0.as_str();
        if facts.project_names.iter().any(|project_name| {
            name == project_name.0
                || name
                    .strip_prefix(project_name.0.as_str())
                    .and_then(|rest| rest.strip_prefix('_'))
                    .is_some_and(|rest| is_test_suffix(&format!("_{rest}")))
        }) {
            return DatabaseOwnerEnum::Project;
        }
        if let Some(copy_facts) = facts.copies.iter().find(|copy_facts| {
            copy_facts.names.iter().any(|copy_name| copy_name.0 == name)
                || copy_facts.codes.iter().any(|code| carries_code(name, code))
        }) {
            return DatabaseOwnerEnum::Copy {
                folder: copy_facts.folder.clone(),
            };
        }
        if let Some(code) = facts.project_names.iter().find_map(|project_name| {
            let rest = name.strip_prefix(project_name.0.as_str())?.strip_prefix('_')?;
            ticket_code(rest)
        }) {
            return DatabaseOwnerEnum::Ticket { code };
        }
        if name.starts_with("test_") {
            return DatabaseOwnerEnum::LooseTest;
        }
        DatabaseOwnerEnum::Other
    }
}

/// Whether a text is only parallel-test suffixes: any number of `_<number>`, then at most one `_test_<number>`.
fn is_test_suffix(text: &str) -> bool {
    let mut rest = text;
    while let Some(after) = rest.strip_prefix('_') {
        let digits = after.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 {
            break;
        }
        rest = &after[digits..];
    }
    rest.is_empty()
        || rest
            .strip_prefix("_test_")
            .is_some_and(|number| !number.is_empty() && number.chars().all(|character| character.is_ascii_digit()))
}

/// Whether a database name holds `_<code>` after some name, followed only by parallel-test suffixes.
fn carries_code(name: &str, code: &str) -> bool {
    code.len() >= 3
        && name
            .match_indices(&format!("_{code}"))
            .any(|(position, needle)| position > 0 && is_test_suffix(&name[position + needle.len()..]))
}

/// The ticket code a database name ends with, such as `ql_175` in `ql_175_2`: letters, `_` and a number of at least two digits,
/// followed only by parallel-test suffixes.
fn ticket_code(rest: &str) -> Option<String> {
    let (letters, after_letters) = rest.split_once('_')?;
    if letters.is_empty() || !letters.chars().all(|character| character.is_ascii_lowercase()) {
        return None;
    }
    let digits = after_letters.chars().take_while(char::is_ascii_digit).count();
    if digits < 2 || !is_test_suffix(&after_letters[digits..]) {
        return None;
    }
    Some(format!("{letters}_{}", &after_letters[..digits]))
}

/// The code a branch's databases are named with: the part after the last `/`, lowercase, with every other
/// character than a letter or digit as `_`.
pub fn branch_code(branch: &str) -> String {
    branch
        .rsplit('/')
        .next()
        .unwrap_or(branch)
        .to_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect()
}
