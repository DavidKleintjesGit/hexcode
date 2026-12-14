use std::path::{Path, PathBuf};

use async_trait::async_trait;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::process::Process;

use crate::config::services::Sources;
use crate::database::entities::{
    DatabaseEntity, DatabaseEntityCollection, DatabaseName, DatabaseServer, FolderDatabasesEntity,
};
use crate::database::repositories::DatabaseRepository;
use crate::disk::read_if_present;

/// Reads the database settings of project folders from their files, and lists the databases on local MySQL
/// servers with the MySQL command-line client.
pub struct MysqlDatabaseRepository {
    mysql_client: String,
}

#[singleton(as = dyn DatabaseRepository)]
async fn mysql_database_repository(sources: Section<Sources>) -> laravel::Result<MysqlDatabaseRepository> {
    Ok(MysqlDatabaseRepository {
        mysql_client: sources.mysql_client.clone(),
    })
}

/// The MySQL connection of a folder's `.env`, credentials included.
struct Connection {
    server: DatabaseServer,
    username: String,
    password: String,
}

/// The settings of a `.env` file, in order, with quotes taken off their values.
fn env_settings(env_text: &str) -> Vec<(String, String)> {
    env_text
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(key, setting_value)| {
            (
                key.trim().to_owned(),
                setting_value.trim().trim_matches(['"', '\'']).to_owned(),
            )
        })
        .collect()
}

fn setting<'a>(settings: &'a [(String, String)], key: &str) -> Option<&'a str> {
    settings
        .iter()
        .find(|(setting_key, _)| setting_key == key)
        .map(|(_, setting_value)| setting_value.as_str())
}

/// Whether a setting's value names a database on a server, not a file or memory.
fn is_server_database(database: &str) -> bool {
    !database.is_empty() && database != ":memory:" && !database.ends_with(".sqlite")
}

/// The database names in `DB_DATABASE`-like settings of a `.env` file.
fn env_database_names(settings: &[(String, String)]) -> Vec<DatabaseName> {
    settings
        .iter()
        .filter(|(key, database)| key.contains("DB_DATABASE") && is_server_database(database))
        .map(|(_, database)| DatabaseName(database.clone()))
        .collect()
}

/// The database names in `DB_DATABASE`-like `<env>` entries of a `phpunit.xml`.
fn phpunit_database_names(phpunit_xml: &str) -> Vec<DatabaseName> {
    phpunit_xml
        .split("<env ")
        .skip(1)
        .filter_map(|env_tag| {
            let attribute = |name: &str| {
                let (_, after) = env_tag.split_once(&format!("{name}=\""))?;
                after.split_once('"').map(|(attribute_value, _)| attribute_value)
            };
            let database = attribute("value")?;
            (attribute("name")?.contains("DB_DATABASE") && is_server_database(database))
                .then(|| DatabaseName(database.to_owned()))
        })
        .collect()
}

/// The local MySQL connection of a `.env` file; `None` for SQLite or a server elsewhere.
fn connection(settings: &[(String, String)]) -> Option<Connection> {
    if setting(settings, "DB_CONNECTION") == Some("sqlite") {
        return None;
    }
    let host = match setting(settings, "DB_HOST")? {
        "127.0.0.1" | "localhost" => "127.0.0.1",
        _ => return None,
    };
    Some(Connection {
        server: DatabaseServer {
            host: host.to_owned(),
            port: setting(settings, "DB_PORT").unwrap_or("3306").parse().ok()?,
        },
        username: setting(settings, "DB_USERNAME").unwrap_or("root").to_owned(),
        password: setting(settings, "DB_PASSWORD").unwrap_or_default().to_owned(),
    })
}

#[async_trait]
impl DatabaseRepository for MysqlDatabaseRepository {
    async fn named_in(&self, folder: &Path) -> laravel::Result<FolderDatabasesEntity> {
        let settings = env_settings(&read_if_present(&folder.join(".env")).await?.unwrap_or_default());
        let testing_settings = env_settings(&read_if_present(&folder.join(".env.testing")).await?.unwrap_or_default());
        let phpunit_xml = read_if_present(&folder.join("phpunit.xml")).await?.unwrap_or_default();
        let mut names = env_database_names(&settings);
        names.extend(env_database_names(&testing_settings));
        names.extend(phpunit_database_names(&phpunit_xml));
        names.sort();
        names.dedup();
        Ok(FolderDatabasesEntity {
            server: connection(&settings).map(|connection| connection.server),
            main: setting(&settings, "DB_DATABASE")
                .filter(|database| is_server_database(database))
                .map(|database| DatabaseName(database.to_owned())),
            names,
        })
    }

    async fn on_servers(&self, project_folders: &[PathBuf]) -> laravel::Result<DatabaseEntityCollection> {
        let mut connections: Vec<Connection> = Vec::new();
        for project_folder in project_folders {
            let settings = env_settings(&read_if_present(&project_folder.join(".env")).await?.unwrap_or_default());
            if let Some(project_connection) = connection(&settings)
                && !connections
                    .iter()
                    .any(|known_connection| known_connection.server == project_connection.server)
            {
                connections.push(project_connection);
            }
        }

        let mut database_entities = Vec::new();
        for server_connection in connections {
            let port = server_connection.server.port.to_string();
            let result = Process::new([
                self.mysql_client.as_str(),
                "--host",
                server_connection.server.host.as_str(),
                "--port",
                port.as_str(),
                "--user",
                server_connection.username.as_str(),
                "--batch",
                "--skip-column-names",
                "--execute",
                "SELECT s.schema_name, COALESCE(SUM(t.data_length + t.index_length), 0) DIV 1048576 \
                 FROM information_schema.schemata s \
                 LEFT JOIN information_schema.tables t ON t.table_schema = s.schema_name \
                 WHERE s.schema_name NOT IN ('mysql', 'sys', 'information_schema', 'performance_schema') \
                 GROUP BY s.schema_name ORDER BY s.schema_name",
            ])
            .env("MYSQL_PWD", server_connection.password.as_str())
            .run()
            .await?;
            if !result.successful() {
                return Err(laravel::Error::msg(format!(
                    "listing the databases on {} failed: {}",
                    server_connection.server.address(),
                    result.error_output().trim()
                )));
            }
            database_entities.extend(result.output().lines().filter_map(|line| {
                let (name, megabytes) = line.split_once('\t')?;
                Some(DatabaseEntity {
                    server: server_connection.server.clone(),
                    name: DatabaseName(name.to_owned()),
                    megabytes: megabytes.trim().parse().unwrap_or(0),
                })
            }));
        }
        Ok(DatabaseEntityCollection(database_entities))
    }
}
