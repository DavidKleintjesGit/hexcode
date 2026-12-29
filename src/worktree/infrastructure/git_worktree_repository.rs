use std::path::{Path, PathBuf};

use async_trait::async_trait;
use laravel::cache;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::prelude::*;
use laravel::process::Process;
use laravel::task;

use crate::config::services::Sources;
use crate::disk::{file_name, folders_in, read_if_present};
use crate::worktree::entities::{
    CommitHash, LocalBranchEntity, LocalBranchEntityCollection, ProjectEntity, ProjectEntityCollection, RepositorySlug,
    WorkingCopyEntity, WorkingCopyEntityCollection,
};
use crate::worktree::repositories::WorktreeRepository;

/// How many git commands run at the same time.
const GIT_AT_ONCE: usize = 4;

/// Reads projects and working copies from the sites folder, and their state from git.
pub struct GitWorktreeRepository {
    sites_path: PathBuf,
}

#[singleton(as = dyn WorktreeRepository)]
async fn git_worktree_repository(sources: Section<Sources>) -> laravel::Result<GitWorktreeRepository> {
    Ok(GitWorktreeRepository {
        sites_path: PathBuf::from(&sources.sites_path),
    })
}

#[async_trait]
impl WorktreeRepository for GitWorktreeRepository {
    async fn present_entries(&self, project_path: &Path, names: &[&'static str]) -> laravel::Result<Vec<&'static str>> {
        let mut present_names = Vec::new();
        for name in names {
            if tokio::fs::try_exists(project_path.join(name)).await? {
                present_names.push(*name);
            }
        }
        Ok(present_names)
    }

    fn is_connected(&self) -> bool {
        self.sites_path.is_dir()
    }

    async fn projects(&self) -> laravel::Result<ProjectEntityCollection> {
        let mut project_entities = Vec::new();
        for project_path in folders_in(&self.sites_path).await? {
            let Some(git_config) = read_if_present(&project_path.join(".git").join("config")).await? else {
                continue;
            };
            project_entities.push(ProjectEntity {
                name: file_name(&project_path),
                repository: bitbucket_origin(&git_config),
                path: project_path,
            });
        }
        Ok(ProjectEntityCollection(project_entities))
    }

    async fn working_copies(
        &self,
        project_entities: &ProjectEntityCollection,
    ) -> laravel::Result<WorkingCopyEntityCollection> {
        let mut places = Vec::new();
        for project_entity in &project_entities.0 {
            let copy_paths = folders_in(&project_entity.path.join(".worktrees")).await?;
            if copy_paths.is_empty() {
                continue;
            }
            let default_target = target_branch(&project_entity.path).await?;
            let long_lived = long_lived_branches(&project_entity.path).await?;
            for copy_path in copy_paths {
                if tokio::fs::try_exists(copy_path.join(".git")).await? {
                    places.push((
                        project_entity.name.clone(),
                        default_target.clone(),
                        long_lived.clone(),
                        copy_path,
                    ));
                }
            }
        }

        let working_copy_entities = task::map(
            places,
            GIT_AT_ONCE,
            async |(project, default_target, long_lived, copy_path)| {
                let target = cut_from(&copy_path, &long_lived).await?.unwrap_or(default_target);
                working_copy(project, target, copy_path, false).await
            },
        )
        .await?;

        Ok(WorkingCopyEntityCollection(working_copy_entities))
    }

    async fn main_copies(
        &self,
        project_entities: &ProjectEntityCollection,
    ) -> laravel::Result<WorkingCopyEntityCollection> {
        let places: Vec<(String, PathBuf)> = project_entities
            .0
            .iter()
            .map(|project_entity| (project_entity.name.clone(), project_entity.path.clone()))
            .collect();
        let working_copy_entities = task::map(places, GIT_AT_ONCE, async |(project, project_path)| {
            let target = target_branch(&project_path).await?;
            working_copy(project, target, project_path, true).await
        })
        .await?;

        Ok(WorkingCopyEntityCollection(working_copy_entities))
    }

    async fn branches(
        &self,
        project_entities: &ProjectEntityCollection,
    ) -> laravel::Result<LocalBranchEntityCollection> {
        let places: Vec<(String, PathBuf)> = project_entities
            .0
            .iter()
            .map(|project_entity| (project_entity.name.clone(), project_entity.path.clone()))
            .collect();
        let branches_per_project = task::map(places, GIT_AT_ONCE, async |(project, project_path)| {
            let listing = git(
                &project_path,
                &[
                    "for-each-ref",
                    "--format=%(refname:short)%09%(worktreepath)",
                    "refs/heads",
                ],
            )
            .await?;
            let local_branch_entities: Vec<LocalBranchEntity> = listing
                .lines()
                .filter_map(|line| {
                    let (name, worktree) = line.split_once('\t')?;
                    Some(LocalBranchEntity {
                        project: project.clone(),
                        name: name.to_owned(),
                        checked_out: !worktree.is_empty(),
                    })
                })
                .collect();
            Ok::<_, laravel::Error>(local_branch_entities)
        })
        .await?;

        Ok(LocalBranchEntityCollection(
            branches_per_project.into_iter().flatten().collect(),
        ))
    }

    async fn has_conflicts(
        &self,
        project_path: &Path,
        target: &CommitHash,
        source: &CommitHash,
    ) -> laravel::Result<bool> {
        // Two commits always merge the same way, so the answer is kept for as long as the cache lasts.
        cache::remember(
            &format!("git-merge-conflicts:{}:{}", target.0, source.0),
            30.days(),
            async || {
                let commit_present = async |commit: &CommitHash| {
                    Process::new(["git", "cat-file", "-e", &format!("{}^{{commit}}", commit.0)])
                        .path(project_path)
                        .run()
                        .await
                        .is_ok_and(|result| result.successful())
                };
                if !(commit_present(target).await && commit_present(source).await) {
                    git(project_path, &["fetch", "--quiet", "--no-tags", "origin"]).await?;
                }
                for commit in [target, source] {
                    if !commit_present(commit).await {
                        return Err(laravel::Error::msg(format!(
                            "commit {} not found in {}",
                            commit.0,
                            project_path.display()
                        )));
                    }
                }

                let result = Process::new([
                    "git",
                    "merge-tree",
                    "--write-tree",
                    "--name-only",
                    "--no-messages",
                    &target.0,
                    &source.0,
                ])
                .path(project_path)
                .run()
                .await?;
                match result.exit_code() {
                    Some(0) => Ok(false),
                    Some(1) => Ok(true),
                    _ => Err(laravel::Error::msg(format!(
                        "git merge-tree failed in {}: {}",
                        project_path.display(),
                        result.error_output()
                    ))),
                }
            },
        )
        .await
    }
}

/// The working copy's branch and how it stands against its remote branch and its target.
async fn working_copy(
    project: String,
    target: String,
    copy_path: PathBuf,
    is_main: bool,
) -> laravel::Result<WorkingCopyEntity> {
    let status = git(&copy_path, &["status", "--porcelain=v2", "--branch"]).await?;
    let mut branch = String::new();
    let mut has_upstream = false;
    let mut ahead_of_upstream = 0;
    let mut changed_files = 0;
    for line in status.lines() {
        if let Some(head) = line.strip_prefix("# branch.head ") {
            branch = head.to_owned();
        } else if line.starts_with("# branch.upstream ") {
            has_upstream = true;
        } else if let Some(counts) = line.strip_prefix("# branch.ab ") {
            ahead_of_upstream = counts
                .split_whitespace()
                .next()
                .and_then(|ahead| ahead.trim_start_matches('+').parse().ok())
                .unwrap_or(0);
        } else if !line.starts_with('#') && !line.is_empty() {
            changed_files += 1;
        }
    }

    let counts = git(
        &copy_path,
        &[
            "rev-list",
            "--left-right",
            "--count",
            &format!("origin/{target}...HEAD"),
        ],
    )
    .await?;
    let mut numbers = counts
        .split_whitespace()
        .map(|number| number.parse::<u32>().unwrap_or(0));
    let behind = numbers.next().unwrap_or(0);
    let ahead_of_target = numbers.next().unwrap_or(0);

    Ok(WorkingCopyEntity {
        name: file_name(&copy_path),
        project,
        is_main,
        path: copy_path,
        branch,
        target,
        has_upstream,
        unpushed: if has_upstream {
            ahead_of_upstream
        } else {
            ahead_of_target
        },
        ahead_of_target,
        behind,
        changed_files,
    })
}

/// The names of the long-lived branches on `origin` a feature branch may be cut from, such as `release`.
async fn long_lived_branches(project_path: &Path) -> laravel::Result<Vec<String>> {
    let references = git(
        project_path,
        &["for-each-ref", "--format=%(refname:lstrip=3)", "refs/remotes/origin"],
    )
    .await?;
    Ok(references
        .lines()
        .map(str::trim)
        .filter(|name| ["main", "master", "release", "develop", "development", "staging"].contains(name))
        .map(str::to_owned)
        .collect())
}

/// The long-lived branch the working copy's branch was cut from: the one it has the fewest own commits
/// against, and of those the one it lags least behind; `None` when there is none to compare with.
async fn cut_from(copy_path: &Path, long_lived: &[String]) -> laravel::Result<Option<String>> {
    let mut closest: Option<((u32, u32), String)> = None;
    for branch_name in long_lived {
        let counts = git(
            copy_path,
            &[
                "rev-list",
                "--left-right",
                "--count",
                &format!("origin/{branch_name}...HEAD"),
            ],
        )
        .await?;
        let mut numbers = counts.split_whitespace().map(|number| number.parse::<u32>().ok());
        let (Some(Some(behind)), Some(Some(ahead))) = (numbers.next(), numbers.next()) else {
            continue;
        };
        if closest.as_ref().is_none_or(|(distance, _)| (ahead, behind) < *distance) {
            closest = Some(((ahead, behind), branch_name.clone()));
        }
    }
    Ok(closest.map(|(_, branch_name)| branch_name))
}

/// The branch `origin/HEAD` points at, such as `master`; `master` when the remote does not say.
async fn target_branch(project_path: &Path) -> laravel::Result<String> {
    let reference = git(project_path, &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"]).await?;
    Ok(reference
        .trim()
        .strip_prefix("origin/")
        .map_or_else(|| "master".to_owned(), str::to_owned))
}

/// The output of a git command in a folder; empty when git exits with an error.
async fn git(folder: &Path, arguments: &[&str]) -> laravel::Result<String> {
    // Leaves the index alone, so git in an editor or GitKraken does not wait for Hexcode's lock, nor Hexcode for theirs.
    let mut command = vec!["git", "--no-optional-locks"];
    command.extend_from_slice(arguments);
    let result = Process::new(command).path(folder).run().await?;
    Ok(if result.successful() {
        result.output().into_owned()
    } else {
        String::new()
    })
}

/// The Bitbucket repository the `origin` remote points at, read from a git config file.
fn bitbucket_origin(git_config: &str) -> Option<RepositorySlug> {
    let mut in_origin = false;
    for line in git_config.lines().map(str::trim) {
        if line.starts_with('[') {
            in_origin = line == "[remote \"origin\"]";
        } else if in_origin && let Some(url) = line.strip_prefix("url = ") {
            let (_, after_host) = url.split_once("bitbucket.org")?;
            let mut parts = after_host
                .trim_start_matches([':', '/'])
                .trim_end_matches(".git")
                .split('/');
            return Some(RepositorySlug {
                workspace: parts.next()?.to_owned(),
                slug: parts.next()?.to_owned(),
            });
        }
    }
    None
}
