use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use laravel::container::singleton;
use laravel::storage;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::session::entities::SessionEntity;
use crate::session::entities::SessionEntityCollection;
use crate::site::repositories::SiteRepository;
use crate::ticket::entities::TicketKey;

const FILE: &str = "personal-work.json";

#[derive(Clone, Deserialize, Serialize)]
pub struct PersonalProject {
    pub name: String,
    pub folder: PathBuf,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct PersonalTask {
    pub code: String,
    pub project: String,
    pub title: String,
    pub description: Option<String>,
    pub branch: Option<String>,
}

#[derive(Default, Deserialize, Serialize)]
pub struct PersonalWork {
    pub projects: Vec<PersonalProject>,
    pub tasks: Vec<PersonalTask>,
    pub links: BTreeMap<String, Option<String>>,
}

impl PersonalWork {
    pub fn task_for(&self, session: &SessionEntity) -> Option<String> {
        if let Some(task) = self.links.get(&session.id.0) {
            return task.clone();
        }
        [
            session.branch.as_deref(),
            session.working_copy.as_deref(),
            Some(session.title.as_str()),
        ]
        .into_iter()
        .flatten()
        .filter(|value| !value.is_empty())
        .find_map(|value| {
            if let Some(task) = self.tasks.iter().find(|task| {
                task.branch.as_deref() == Some(value)
                    || value
                        .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '-')
                        .any(|part| part.eq_ignore_ascii_case(&task.code))
            }) {
                return Some(task.code.clone());
            }
            TicketKey::find_in(value).map(|key| key.0)
        })
    }
}

pub struct PersonalWorkStore(Mutex<()>);

#[singleton]
async fn personal_work_store() -> laravel::Result<PersonalWorkStore> {
    Ok(PersonalWorkStore(Mutex::new(())))
}

impl PersonalWorkStore {
    pub async fn read(&self) -> laravel::Result<PersonalWork> {
        let _lock = self.0.lock().await;
        read().await
    }

    pub async fn add_project(&self, name: String, folder: PathBuf) -> laravel::Result<bool> {
        self.change(|work| {
            if work
                .projects
                .iter()
                .any(|project| project.name.eq_ignore_ascii_case(&name) || same_folder(&project.folder, &folder))
            {
                return false;
            }
            work.projects.push(PersonalProject { name, folder });
            true
        })
        .await
    }

    pub async fn add_task(
        &self,
        project: String,
        title: String,
        description: Option<String>,
        branch: Option<String>,
        sessions: Vec<String>,
        existing_projects: &[String],
    ) -> laravel::Result<bool> {
        self.change(|work| {
            if (!existing_projects.contains(&project) && !work.projects.iter().any(|entry| entry.name == project))
                || sessions
                    .iter()
                    .any(|id| work.links.get(id).is_some_and(Option::is_some))
            {
                return false;
            }
            let next = work
                .tasks
                .iter()
                .filter_map(|task| task.code.strip_prefix("T-")?.parse::<u64>().ok())
                .max()
                .unwrap_or_default()
                + 1;
            let code = format!("T-{next}");
            for session in sessions {
                work.links.insert(session, Some(code.clone()));
            }
            work.tasks.push(PersonalTask {
                code,
                project,
                title,
                description,
                branch,
            });
            true
        })
        .await
    }

    pub async fn link_session(&self, session: String, code: Option<String>) -> laravel::Result<()> {
        self.change(|work| {
            work.links.insert(session, code);
            true
        })
        .await?;
        Ok(())
    }

    async fn change(&self, update: impl FnOnce(&mut PersonalWork) -> bool) -> laravel::Result<bool> {
        let _lock = self.0.lock().await;
        let mut work = read().await?;
        let changed = update(&mut work);
        if changed {
            storage::put(FILE, serde_json::to_vec_pretty(&work)?).await?;
        }
        Ok(changed)
    }
}

async fn read() -> laravel::Result<PersonalWork> {
    if storage::missing(FILE).await? {
        return Ok(PersonalWork::default());
    }
    storage::json(FILE).await
}

pub async fn project_folder(value: &str) -> Option<PathBuf> {
    let path = Path::new(value);
    if !path.is_absolute() {
        return None;
    }
    let path = tokio::fs::canonicalize(path).await.ok()?;
    tokio::fs::metadata(&path).await.ok()?.is_dir().then_some(path)
}

pub fn same_folder(first: &Path, second: &Path) -> bool {
    folder_name(first) == folder_name(second)
}

fn folder_name(path: &Path) -> String {
    let path = path.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
    path.trim_start_matches("//?/").trim_end_matches('/').to_owned()
}

pub fn apply_projects(work: &PersonalWork, sessions: &mut SessionEntityCollection) {
    for session in &mut sessions.0 {
        let folder = folder_name(&session.folder);
        if let Some(project) = work
            .projects
            .iter()
            .filter(|project| {
                let root = folder_name(&project.folder);
                folder == root || folder.strip_prefix(&root).is_some_and(|rest| rest.starts_with('/'))
            })
            .max_by_key(|project| project.folder.as_os_str().len())
        {
            session.project = Some(project.name.clone());
        }
    }
}

#[derive(Serialize)]
pub struct ProjectPreview {
    pub git: bool,
    pub herd: Vec<String>,
    pub sessions: Vec<String>,
}

pub async fn preview(
    folder: &Path,
    sites: &dyn SiteRepository,
    sessions: &SessionEntityCollection,
) -> laravel::Result<ProjectPreview> {
    let root = folder_name(folder);
    let sessions = sessions
        .0
        .iter()
        .filter(|session| {
            let folder = folder_name(&session.folder);
            folder == root || folder.strip_prefix(&root).is_some_and(|rest| rest.starts_with('/'))
        })
        .map(|session| session.id.0.clone())
        .collect();
    let herd = sites
        .all()
        .await
        .unwrap_or_else(|error| {
            tracing::warn!(%error, "Herd sites not read for project preview");
            crate::site::entities::SiteEntityCollection(Vec::new())
        })
        .0
        .into_iter()
        .filter(|site| same_folder(&site.folder, folder))
        .map(|site| site.url)
        .collect();
    Ok(ProjectPreview {
        git: tokio::fs::try_exists(folder.join(".git")).await?,
        herd,
        sessions,
    })
}
