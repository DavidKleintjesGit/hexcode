use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Where Hexcode reads its board, sessions, rules and skills from.
#[derive(Debug, Clone, Section)]
pub struct Sources {
    /// The folder holding every project, one per subfolder.
    #[env("HEXCODE_SITES_PATH", default = "C:/Sites")]
    pub sites_path: String,

    /// Claude's own folder, with the global rules and skills.
    #[env("HEXCODE_CLAUDE_HOME")]
    pub claude_home: Option<String>,

    /// The folder where Claude Desktop keeps one file per Code session.
    #[env("HEXCODE_DESKTOP_SESSIONS_PATH")]
    pub desktop_sessions_path: Option<String>,

    /// Herd's own folder, with its `bin` and `config\valet` folders.
    #[env("HEXCODE_HERD_PATH")]
    pub herd_path: Option<String>,

    /// The MySQL command-line client that lists the databases on the local MySQL servers.
    #[env("HEXCODE_MYSQL_CLIENT", default = "mysql")]
    pub mysql_client: String,
}

/// Jira Cloud, read with the Atlassian e-mail address and an API token.
#[derive(Debug, Clone, Section)]
pub struct Jira {
    #[env("JIRA_BASE_URL")]
    pub base_url: Option<String>,

    #[env("ATLASSIAN_EMAIL")]
    pub email: Option<String>,

    #[env("JIRA_TOKEN")]
    pub token: Option<String>,
}

/// Bitbucket Cloud, read with the Atlassian e-mail address and an API token.
#[derive(Debug, Clone, Section)]
pub struct Bitbucket {
    /// The workspaces to read, separated by commas, such as `first-workspace,second-workspace`.
    #[env("BITBUCKET_WORKSPACE")]
    pub workspace: Option<String>,

    /// The user's display name on Bitbucket; only pull requests they wrote reach the board.
    #[env("BITBUCKET_ME")]
    pub me: Option<String>,

    #[env("ATLASSIAN_EMAIL")]
    pub email: Option<String>,

    #[env("BITBUCKET_TOKEN")]
    pub token: Option<String>,
}
