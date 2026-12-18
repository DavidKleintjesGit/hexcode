use std::path::PathBuf;

/// The hash of a git commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitHash(pub String);

/// A repository on Bitbucket, by its workspace and slug.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RepositorySlug {
    pub workspace: String,
    pub slug: String,
}

/// A project folder under the sites folder that is a git repository.
#[derive(Clone)]
pub struct ProjectEntity {
    pub name: String,
    pub path: PathBuf,
    pub repository: Option<RepositorySlug>,
}

pub struct ProjectEntityCollection(pub Vec<ProjectEntity>);

/// A working copy of a project on its own branch, with its git state as it is now.
pub struct WorkingCopyEntity {
    pub project: String,
    /// Whether this is the project's own folder rather than a copy in its `.worktrees` folder.
    pub is_main: bool,
    pub name: String,
    pub path: PathBuf,
    pub branch: String,
    pub target: String,
    pub has_upstream: bool,
    /// Commits on this branch that are not on its remote branch, or on the target when it has none.
    pub unpushed: u32,
    /// Commits on this branch that its target does not have yet.
    pub ahead_of_target: u32,
    /// Commits on the target that this branch does not have yet.
    pub behind: u32,
    pub changed_files: u32,
}

pub struct WorkingCopyEntityCollection(pub Vec<WorkingCopyEntity>);

/// A branch in a project's own repository.
pub struct LocalBranchEntity {
    pub project: String,
    pub name: String,
    /// Whether the branch is checked out in any worktree registered with Git.
    pub checked_out: bool,
}

pub struct LocalBranchEntityCollection(pub Vec<LocalBranchEntity>);

impl ProjectEntityCollection {
    /// The project kept in a repository, by its slug.
    pub fn by_repository(&self, repository_slug: &RepositorySlug) -> Option<&ProjectEntity> {
        self.0
            .iter()
            .find(|project_entity| project_entity.repository.as_ref() == Some(repository_slug))
    }

    pub fn repositories(&self) -> Vec<RepositorySlug> {
        self.0
            .iter()
            .filter_map(|project_entity| project_entity.repository.clone())
            .collect()
    }

    /// The projects among these with one of these names.
    pub fn only(&self, project_names: &[String]) -> Self {
        Self(
            self.0
                .iter()
                .filter(|project_entity| project_names.contains(&project_entity.name))
                .cloned()
                .collect(),
        )
    }

    /// The folder of the project with this name, as Windows writes it.
    pub fn folder_of(&self, project_name: &str) -> Option<String> {
        self.0
            .iter()
            .find(|project_entity| project_entity.name == project_name)
            .map(|project_entity| project_entity.path.to_string_lossy().replace('/', "\\"))
    }

    pub fn names(&self) -> Vec<String> {
        self.0
            .iter()
            .map(|project_entity| project_entity.name.clone())
            .collect()
    }
}
