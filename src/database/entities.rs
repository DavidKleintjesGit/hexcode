/// A database's name on its server.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DatabaseName(pub String);

/// A database together with its server, as `host:port/name`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatabaseKey(pub String);

/// A MySQL server a folder's settings reach, by its address.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DatabaseServer {
    pub host: String,
    pub port: u16,
}

impl DatabaseServer {
    /// The server as `host:port`.
    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

/// The databases a folder's `.env`, `.env.testing` and `phpunit.xml` name, and the server its `.env` reaches.
pub struct FolderDatabasesEntity {
    /// The server of the folder's MySQL connection; `None` when it uses no MySQL server.
    pub server: Option<DatabaseServer>,
    /// The database of the `DB_DATABASE` setting.
    pub main: Option<DatabaseName>,
    /// Every database name the folder's settings hold, the main one included.
    pub names: Vec<DatabaseName>,
}

/// A database on a local MySQL server, with the space it takes.
#[derive(Clone)]
pub struct DatabaseEntity {
    pub server: DatabaseServer,
    pub name: DatabaseName,
    pub megabytes: u64,
}

impl DatabaseEntity {
    pub fn key(&self) -> DatabaseKey {
        DatabaseKey(format!("{}/{}", self.server.address(), self.name.0))
    }
}

pub struct DatabaseEntityCollection(pub Vec<DatabaseEntity>);
