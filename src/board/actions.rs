use std::sync::Arc;

use laravel::time::Timestamp;

use crate::archive::entities::{CardArchiveEntity, CardArchiveEntityCollection};
use crate::archive::policies::{ArchivedCardFactsObject, ArchivedCardPolicy};
use crate::archive::repositories::ArchiveRepository;
use crate::board::entities::{
    BoardEntity, CardCopyEntity, CardEntity, CardKey, CardSessionEntity, LooseCopyEntity, SourceEntity,
    SourceEntityCollection, SourceEnum,
};
use crate::board::policies::{
    CardColumnEnum, CardColumnFactsObject, CardColumnPolicy, CardStateFactsObject, CardStatePolicy, CopyFactsObject,
    LocalBranchFactsObject, ReviewFactsObject, ReviewRoundFactsObject, TicketProjectEnum, TicketProjectFactsObject,
    TicketProjectPolicy,
};
use crate::board::repositories::BoardSnapshotRepository;
use crate::database::entities::{DatabaseEntity, DatabaseEntityCollection, DatabaseName};
use crate::database::policies::{
    CopyDatabasesFactsObject, DatabaseOwnerEnum, DatabaseOwnerFactsObject, DatabaseOwnerPolicy, branch_code,
};
use crate::database::repositories::DatabaseRepository;
use crate::pull_request::entities::{
    BuildStateEnum, BuildStatusEntityCollection, PullRequestEntity, PullRequestEntityCollection, PullRequestStateEnum,
};
use crate::pull_request::repositories::PullRequestRepository;
use crate::review::entities::ReviewRoundEntityCollection;
use crate::review::repositories::ReviewRoundRepository;
use crate::session::entities::{SessionEntity, SessionEntityCollection};
use crate::session::repositories::SessionRepository;
use crate::site::entities::SiteEntityCollection;
use crate::site::repositories::SiteRepository;
use crate::ticket::entities::{TicketEntity, TicketEntityCollection, TicketKey};
use crate::ticket::repositories::TicketRepository;
use crate::worktree::entities::{
    LocalBranchEntity, LocalBranchEntityCollection, ProjectEntityCollection, WorkingCopyEntity,
    WorkingCopyEntityCollection,
};
use crate::worktree::repositories::WorktreeRepository;

/// How many pull requests are tried for conflicts at the same time.
const PULL_REQUEST_CHECKS_AT_ONCE: usize = 8;

/// How far back a merged pull request still shows in the done column.
const MERGED_DAYS: i64 = 14;

/// The stores the board is built from.
#[derive(Clone, Copy)]
pub struct BoardSourcesObject<'a> {
    pub snapshot_repository: &'a dyn BoardSnapshotRepository,
    pub ticket_repository: &'a dyn TicketRepository,
    pub pull_request_repository: &'a dyn PullRequestRepository,
    pub worktree_repository: &'a dyn WorktreeRepository,
    pub session_repository: &'a dyn SessionRepository,
    pub site_repository: &'a dyn SiteRepository,
    pub review_round_repository: &'a dyn ReviewRoundRepository,
    pub database_repository: &'a dyn DatabaseRepository,
}

/// Shows the board as it was last built in the background, or builds it when there is none yet.
pub struct ShowBoardAction {
    pub now: Timestamp,
}

impl ShowBoardAction {
    /// # Errors
    ///
    /// Returns an error when the board cannot be built.
    pub async fn handle(self, sources: BoardSourcesObject<'_>) -> laravel::Result<Arc<BoardEntity>> {
        if let Some(board_entity) = sources.snapshot_repository.latest() {
            return Ok(board_entity);
        }
        RefreshBoardAction { now: self.now }.handle(sources).await
    }
}

/// Shows the board with its archived cards, each with whether it changed since it was archived.
pub struct ShowBoardPageAction {
    pub now: Timestamp,
}

impl ShowBoardPageAction {
    /// # Errors
    ///
    /// Returns an error when the board cannot be built or the archive cannot be read.
    pub async fn handle(
        self,
        sources: BoardSourcesObject<'_>,
        archive_repository: &dyn ArchiveRepository,
    ) -> laravel::Result<(Arc<BoardEntity>, CardArchiveEntityCollection)> {
        let board_entity = ShowBoardAction { now: self.now }.handle(sources).await?;
        let archive_record_entities = archive_repository.all().await?;
        let card_archive_entities = archive_record_entities
            .0
            .into_iter()
            .filter(|archive_record_entity| archive_record_entity.archived)
            .filter_map(|archive_record_entity| {
                let card_entity = board_entity
                    .cards
                    .iter()
                    .find(|card_entity| card_entity.key == archive_record_entity.key)?;
                Some(CardArchiveEntity {
                    state: ArchivedCardPolicy.decide(ArchivedCardFactsObject {
                        status_at_archiving: archive_record_entity.status_at_archiving,
                        current_status: card_entity.state.status.label(),
                    }),
                    key: archive_record_entity.key,
                })
            })
            .collect();
        Ok((board_entity, CardArchiveEntityCollection(card_archive_entities)))
    }
}

/// Builds the board anew from every source and keeps it as the latest.
pub struct RefreshBoardAction {
    pub now: Timestamp,
}

impl RefreshBoardAction {
    /// # Errors
    ///
    /// Returns an error when the board cannot be built.
    pub async fn handle(self, sources: BoardSourcesObject<'_>) -> laravel::Result<Arc<BoardEntity>> {
        let board_entity = Arc::new(BuildBoardAction { now: self.now }.handle(sources).await?);
        sources.snapshot_repository.keep(Arc::clone(&board_entity));
        Ok(board_entity)
    }
}

/// Builds the board from the user's open tickets and pull requests, and finds by ticket key the working
/// copy, local branch and Claude session of each. Working copies that belong to no card are listed apart.
/// A source that fails leaves its part of the board empty.
pub struct BuildBoardAction {
    pub now: Timestamp,
}

/// The pieces that belong to one card, while they are gathered.
struct Gathered<'a> {
    key: CardKey,
    ticket: Option<&'a TicketEntity>,
    pull_request: Option<&'a PullRequestEntity>,
    working_copy: Option<&'a WorkingCopyEntity>,
    local_branch: Option<&'a LocalBranchEntity>,
    /// Whether the open pull request conflicts with its destination; `None` when not looked at.
    has_conflicts: Option<bool>,
    /// The builds on the open pull request's last commit; `None` when not looked at.
    builds: Option<BuildStatusEntityCollection>,
    /// The number of open comments on the open pull request; `None` when not looked at.
    open_comments: Option<u32>,
}

impl BuildBoardAction {
    /// # Errors
    ///
    /// Returns an error when the moment two weeks back cannot be expressed.
    pub async fn handle(self, sources: BoardSourcesObject<'_>) -> laravel::Result<BoardEntity> {
        let BoardSourcesObject {
            ticket_repository,
            pull_request_repository,
            worktree_repository,
            session_repository,
            site_repository,
            review_round_repository,
            database_repository,
            ..
        } = sources;
        let merged_since = Timestamp::from_second(self.now.as_second() - MERGED_DAYS * 24 * 60 * 60)?;

        let project_entities = worktree_repository
            .projects()
            .await
            .unwrap_or_else(|error| skipped("projects", error, ProjectEntityCollection(Vec::new())));
        let repositories = project_entities.repositories();
        let (
            working_copy_entities,
            local_branch_entities,
            pull_request_entities,
            ticket_entities,
            session_entities,
            site_entities,
            review_round_entities,
        ) = tokio::join!(
            worktree_repository.working_copies(&project_entities),
            worktree_repository.branches(&project_entities),
            pull_request_repository.mine(&repositories, merged_since),
            ticket_repository.assigned_open(),
            session_repository.all_open(),
            site_repository.all(),
            review_round_repository.all(),
        );
        let review_round_entities = review_round_entities
            .unwrap_or_else(|error| skipped("review rounds", error, ReviewRoundEntityCollection(Vec::new())));
        let site_entities =
            site_entities.unwrap_or_else(|error| skipped("sites", error, SiteEntityCollection(Vec::new())));
        let working_copy_entities = working_copy_entities
            .unwrap_or_else(|error| skipped("working copies", error, WorkingCopyEntityCollection(Vec::new())));
        let local_branch_entities = local_branch_entities
            .unwrap_or_else(|error| skipped("branches", error, LocalBranchEntityCollection(Vec::new())));
        let pull_request_entities = pull_request_entities
            .unwrap_or_else(|error| skipped("pull requests", error, PullRequestEntityCollection(Vec::new())));
        let ticket_entities =
            ticket_entities.unwrap_or_else(|error| skipped("tickets", error, TicketEntityCollection(Vec::new())));
        let session_entities =
            session_entities.unwrap_or_else(|error| skipped("sessions", error, SessionEntityCollection(Vec::new())));

        let mut gathered: Vec<Gathered> = ticket_entities
            .0
            .iter()
            .map(|ticket_entity| Gathered {
                key: CardKey(ticket_entity.key.0.clone()),
                ticket: Some(ticket_entity),
                pull_request: None,
                working_copy: None,
                local_branch: None,
                has_conflicts: None,
                builds: None,
                open_comments: None,
            })
            .collect();

        for pull_request_entity in &pull_request_entities.0 {
            let key = key_in(&[&pull_request_entity.source_branch, &pull_request_entity.title])
                .unwrap_or_else(|| CardKey(pull_request_entity.source_branch.clone()));
            let position = gathered
                .iter()
                .position(|gathered_card| gathered_card.key == key)
                .unwrap_or_else(|| {
                    gathered.push(Gathered {
                        key,
                        ticket: None,
                        pull_request: None,
                        working_copy: None,
                        local_branch: None,
                        has_conflicts: None,
                        builds: None,
                        open_comments: None,
                    });
                    gathered.len() - 1
                });
            let gathered_card = &mut gathered[position];
            let replaces = gathered_card.pull_request.is_none_or(|known_pull_request| {
                known_pull_request.state == PullRequestStateEnum::Merged
                    && pull_request_entity.state == PullRequestStateEnum::Open
            });
            if replaces {
                gathered_card.pull_request = Some(pull_request_entity);
            }
        }

        // A project folder counts as a card's working copy when it has the card's branch checked out.
        let card_keys: Vec<CardKey> = gathered.iter().map(|gathered_card| gathered_card.key.clone()).collect();
        let checked_out_projects: Vec<String> = local_branch_entities
            .0
            .iter()
            .filter(|local_branch_entity| {
                local_branch_entity.checked_out
                    && key_in(&[&local_branch_entity.name]).is_some_and(|key| card_keys.contains(&key))
            })
            .map(|local_branch_entity| local_branch_entity.project.clone())
            .collect();
        let main_copy_entities = worktree_repository
            .main_copies(&project_entities.only(&checked_out_projects))
            .await
            .unwrap_or_else(|error| skipped("project folders", error, WorkingCopyEntityCollection(Vec::new())));

        // When several projects have the card's branch, the project of its pull request comes first.
        for gathered_card in &mut gathered {
            let key = &gathered_card.key;
            let pull_request_project = gathered_card
                .pull_request
                .and_then(|pull_request_entity| project_entities.by_repository(&pull_request_entity.repository))
                .map(|project_entity| project_entity.name.as_str());
            let card_working_copies =
                working_copy_entities
                    .0
                    .iter()
                    .chain(&main_copy_entities.0)
                    .filter(|working_copy_entity| {
                        key_in(&[&working_copy_entity.branch, &working_copy_entity.name]).as_ref() == Some(key)
                            || working_copy_entity.branch == key.0
                    });
            let card_local_branches = local_branch_entities.0.iter().filter(|local_branch_entity| {
                key_in(&[&local_branch_entity.name]).as_ref() == Some(key) || local_branch_entity.name == key.0
            });
            let working_copy = card_working_copies
                .clone()
                .find(|working_copy_entity| Some(working_copy_entity.project.as_str()) == pull_request_project)
                .or_else(|| card_working_copies.clone().next());
            let local_branch = card_local_branches
                .clone()
                .find(|local_branch_entity| Some(local_branch_entity.project.as_str()) == pull_request_project)
                .or_else(|| card_local_branches.clone().next());
            gathered_card.working_copy = working_copy;
            gathered_card.local_branch = local_branch;
        }

        let open_pull_requests: Vec<(usize, &PullRequestEntity)> = gathered
            .iter()
            .enumerate()
            .filter_map(|(position, gathered_card)| Some((position, gathered_card.pull_request?)))
            .filter(|(_, pull_request_entity)| pull_request_entity.state == PullRequestStateEnum::Open)
            .collect();
        let pull_request_answers = laravel::task::map(
            open_pull_requests,
            PULL_REQUEST_CHECKS_AT_ONCE,
            async |(position, pull_request_entity)| {
                let project_path = project_entities
                    .0
                    .iter()
                    .find(|project_entity| project_entity.repository.as_ref() == Some(&pull_request_entity.repository))
                    .map(|project_entity| project_entity.path.clone());
                let conflicts = async {
                    match (
                        project_path,
                        &pull_request_entity.destination_commit,
                        &pull_request_entity.source_commit,
                    ) {
                        (Some(project_path), Some(target), Some(source)) => worktree_repository
                            .has_conflicts(&project_path, target, source)
                            .await
                            .map_err(|error| tracing::warn!(%error, "conflicts not checked"))
                            .ok(),
                        _ => None,
                    }
                };
                let builds = async {
                    let source = pull_request_entity.source_commit.as_ref()?;
                    pull_request_repository
                        .build_statuses(&pull_request_entity.repository, source)
                        .await
                        .map_err(|error| tracing::warn!(%error, "builds not checked"))
                        .ok()
                };
                let open_comments = async {
                    if pull_request_entity.comment_count == 0 {
                        return Some(0);
                    }
                    pull_request_repository
                        .open_comments(&pull_request_entity.repository, pull_request_entity.id)
                        .await
                        .map_err(|error| tracing::warn!(%error, "comments not checked"))
                        .ok()
                        .map(|pull_request_comment_entities| pull_request_comment_entities.count())
                };
                let (has_conflicts, builds, open_comments) = tokio::join!(conflicts, builds, open_comments);
                Ok::<_, laravel::Error>((position, has_conflicts, builds, open_comments))
            },
        )
        .await?;
        for (position, has_conflicts, builds, open_comments) in pull_request_answers {
            gathered[position].has_conflicts = has_conflicts;
            gathered[position].builds = builds;
            gathered[position].open_comments = open_comments;
        }

        let mut database_owners = database_owners(&project_entities, &working_copy_entities, database_repository).await;

        let loose_copies = working_copy_entities
            .0
            .iter()
            .filter(|working_copy_entity| {
                !gathered.iter().any(|gathered_card| {
                    gathered_card
                        .working_copy
                        .is_some_and(|attached_copy| attached_copy.path == working_copy_entity.path)
                })
            })
            .map(|working_copy_entity| LooseCopyEntity {
                project: working_copy_entity.project.clone(),
                name: working_copy_entity.name.clone(),
                branch: working_copy_entity.branch.clone(),
                folder: copy_folder(working_copy_entity),
                project_folder: project_entities.folder_of(&working_copy_entity.project),
                databases: database_owners.take_for_copy(&copy_folder(working_copy_entity)),
                site_url: site_entities
                    .for_folder(&working_copy_entity.path)
                    .map(|site_entity| site_entity.url.clone()),
                state: CardStatePolicy.decide(CardStateFactsObject {
                    column: CardColumnEnum::Busy,
                    ticket_status: None,
                    review: None,
                    copy: Some(copy_facts(working_copy_entity)),
                    local_branch: None,
                    session_running: false,
                    target: working_copy_entity.target.clone(),
                }),
            })
            .collect();

        let project_names = project_entities.names();
        let cards = gathered
            .into_iter()
            .map(|gathered_card| {
                let session_entity = session_entities.0.iter().find(|session_entity| {
                    let in_copy = gathered_card.working_copy.is_some_and(|working_copy_entity| {
                        !working_copy_entity.is_main
                            && session_entity.project.as_deref() == Some(working_copy_entity.project.as_str())
                            && session_entity.working_copy.as_deref() == Some(working_copy_entity.name.as_str())
                    });
                    in_copy || key_in(&[&session_entity.title]).as_ref() == Some(&gathered_card.key)
                });
                let databases = database_owners.take_for_card(&gathered_card);
                card(
                    gathered_card,
                    databases,
                    session_entity,
                    &project_entities,
                    &project_names,
                    &site_entities,
                    &review_round_entities,
                )
            })
            .collect();

        Ok(BoardEntity {
            cards,
            loose_copies,
            loose_databases: database_owners.tickets,
            loose_test_databases: database_owners.loose_tests,
        })
    }
}

/// The first ticket key in any of these texts, as a card key.
fn key_in(texts: &[&str]) -> Option<CardKey> {
    texts
        .iter()
        .find_map(|text| TicketKey::find_in(text))
        .map(|ticket_key| CardKey(ticket_key.0))
}

/// A working copy's folder as the board shows it, with Windows slashes.
fn copy_folder(working_copy_entity: &WorkingCopyEntity) -> String {
    working_copy_entity.path.to_string_lossy().replace('/', "\\")
}

/// The databases on the local servers sorted by whom they belong to, so each is handed out once.
#[derive(Default)]
struct DatabaseOwners {
    copies: Vec<(String, DatabaseEntity)>,
    tickets: Vec<(String, DatabaseEntity)>,
    loose_tests: Vec<DatabaseEntity>,
}

impl DatabaseOwners {
    /// Takes the databases of the working copy in this folder.
    fn take_for_copy(&mut self, folder: &str) -> Vec<DatabaseEntity> {
        let (taken, kept) = std::mem::take(&mut self.copies)
            .into_iter()
            .partition(|(copy_folder, _)| copy_folder == folder);
        self.copies = kept;
        taken.into_iter().map(|(_, database_entity)| database_entity).collect()
    }

    /// Takes the databases of a card: those of its working copy, and those named with its ticket's code.
    fn take_for_card(&mut self, gathered_card: &Gathered) -> Vec<DatabaseEntity> {
        let mut databases = gathered_card
            .working_copy
            .filter(|working_copy_entity| !working_copy_entity.is_main)
            .map(|working_copy_entity| self.take_for_copy(&copy_folder(working_copy_entity)))
            .unwrap_or_default();
        let code = branch_code(&gathered_card.key.0);
        let (taken, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.tickets)
            .into_iter()
            .partition(|(ticket_code, _)| *ticket_code == code);
        self.tickets = kept;
        databases.extend(taken.into_iter().map(|(_, database_entity)| database_entity));
        databases
    }
}

/// Reads the databases on the local servers and what every project folder and working copy names, and asks
/// [`DatabaseOwnerPolicy`] whom each database belongs to. A failing server leaves the databases out.
async fn database_owners(
    project_entities: &ProjectEntityCollection,
    working_copy_entities: &WorkingCopyEntityCollection,
    database_repository: &dyn DatabaseRepository,
) -> DatabaseOwners {
    let project_folders: Vec<std::path::PathBuf> = project_entities
        .0
        .iter()
        .map(|project_entity| project_entity.path.clone())
        .collect();
    let database_entities = database_repository
        .on_servers(&project_folders)
        .await
        .unwrap_or_else(|error| skipped("databases", error, DatabaseEntityCollection(Vec::new())));
    if database_entities.0.is_empty() {
        return DatabaseOwners::default();
    }

    let mut project_names: Vec<DatabaseName> = Vec::new();
    for project_folder in &project_folders {
        match database_repository.named_in(project_folder).await {
            Ok(folder_databases_entity) => project_names.extend(folder_databases_entity.names),
            Err(error) => {
                tracing::warn!(%error, "project databases not read");
                return DatabaseOwners::default();
            }
        }
    }

    let mut copies: Vec<CopyDatabasesFactsObject> = Vec::new();
    for working_copy_entity in working_copy_entities
        .0
        .iter()
        .filter(|working_copy_entity| !working_copy_entity.is_main)
    {
        let names = match database_repository.named_in(&working_copy_entity.path).await {
            Ok(folder_databases_entity) => folder_databases_entity.names,
            Err(error) => {
                tracing::warn!(%error, "working copy databases not read");
                Vec::new()
            }
        };
        let mut codes = vec![branch_code(&working_copy_entity.branch)];
        codes.extend(names.iter().filter_map(|copy_name| {
            project_names
                .iter()
                .filter_map(|project_name| copy_name.0.strip_prefix(project_name.0.as_str())?.strip_prefix('_'))
                .min_by_key(|code| code.len())
                .map(str::to_owned)
        }));
        copies.push(CopyDatabasesFactsObject {
            folder: copy_folder(working_copy_entity),
            names,
            codes,
        });
    }

    let mut database_owners = DatabaseOwners::default();
    for database_entity in database_entities.0 {
        match DatabaseOwnerPolicy.decide(DatabaseOwnerFactsObject {
            name: &database_entity.name,
            project_names: &project_names,
            copies: &copies,
        }) {
            DatabaseOwnerEnum::Copy { folder } => database_owners.copies.push((folder, database_entity)),
            DatabaseOwnerEnum::Ticket { code } => database_owners.tickets.push((code, database_entity)),
            DatabaseOwnerEnum::LooseTest => database_owners.loose_tests.push(database_entity),
            DatabaseOwnerEnum::Project | DatabaseOwnerEnum::Other => {}
        }
    }
    database_owners
}

fn copy_facts(working_copy_entity: &WorkingCopyEntity) -> CopyFactsObject {
    CopyFactsObject {
        is_main: working_copy_entity.is_main,
        has_upstream: working_copy_entity.has_upstream,
        unpushed: working_copy_entity.unpushed,
        ahead_of_target: working_copy_entity.ahead_of_target,
        behind: working_copy_entity.behind,
        changed_files: working_copy_entity.changed_files,
    }
}

fn card(
    gathered_card: Gathered,
    databases: Vec<DatabaseEntity>,
    session_entity: Option<&SessionEntity>,
    project_entities: &ProjectEntityCollection,
    project_names: &[String],
    site_entities: &SiteEntityCollection,
    review_round_entities: &ReviewRoundEntityCollection,
) -> CardEntity {
    let Gathered {
        key,
        ticket,
        pull_request,
        working_copy,
        local_branch,
        has_conflicts,
        builds,
        open_comments,
    } = gathered_card;

    let column = CardColumnPolicy.decide(CardColumnFactsObject {
        has_open_pull_request: pull_request
            .is_some_and(|pull_request_entity| pull_request_entity.state == PullRequestStateEnum::Open),
        has_merged_pull_request: pull_request
            .is_some_and(|pull_request_entity| pull_request_entity.state == PullRequestStateEnum::Merged),
        has_working_copy: working_copy.is_some(),
        has_local_branch: local_branch.is_some(),
        ticket_in_progress: ticket.is_some_and(|ticket_entity| ticket_entity.in_progress),
    });

    let target = pull_request
        .map(|pull_request_entity| pull_request_entity.destination_branch.clone())
        .or_else(|| working_copy.map(|working_copy_entity| working_copy_entity.target.clone()))
        .unwrap_or_else(|| "master".to_owned());

    let state = CardStatePolicy.decide(CardStateFactsObject {
        column,
        ticket_status: ticket.map(|ticket_entity| ticket_entity.status.clone()),
        review: pull_request
            .filter(|pull_request_entity| pull_request_entity.state == PullRequestStateEnum::Open)
            .map(|pull_request_entity| ReviewFactsObject {
                draft: pull_request_entity.draft,
                reviewers: pull_request_entity.reviewers,
                approvals: pull_request_entity.approvals,
                changes_requested: pull_request_entity.changes_requested,
                has_conflicts,
                build_states: builds.as_ref().map(BuildStatusEntityCollection::states),
                failed_builds: builds
                    .as_ref()
                    .map(|build_status_entities| {
                        build_status_entities
                            .0
                            .iter()
                            .filter(|build_status_entity| build_status_entity.state == BuildStateEnum::Failed)
                            .map(|build_status_entity| build_status_entity.name.clone())
                            .collect()
                    })
                    .unwrap_or_default(),
                open_comments,
                review_round: review_round_entities
                    .for_branch(&pull_request_entity.repository, &pull_request_entity.source_branch)
                    .map(|review_round_entity| ReviewRoundFactsObject {
                        reviewed_commit: review_round_entity.commit.0.clone(),
                        findings: review_round_entity.findings,
                    }),
                source_commit: pull_request_entity
                    .source_commit
                    .as_ref()
                    .map(|commit_hash| commit_hash.0.clone()),
            }),
        copy: working_copy.map(copy_facts),
        local_branch: local_branch.map(|local_branch_entity| LocalBranchFactsObject {
            checked_out: local_branch_entity.checked_out,
        }),
        session_running: session_entity.is_some_and(|session_entity| session_entity.running),
        target: target.clone(),
    });

    let project = working_copy
        .map(|working_copy_entity| working_copy_entity.project.clone())
        .or_else(|| {
            pull_request.and_then(|pull_request_entity| {
                project_entities
                    .by_repository(&pull_request_entity.repository)
                    .map(|project_entity| project_entity.name.clone())
            })
        })
        .or_else(|| local_branch.map(|local_branch_entity| local_branch_entity.project.clone()))
        .or_else(|| {
            ticket.and_then(|ticket_entity| {
                match TicketProjectPolicy.decide(TicketProjectFactsObject {
                    labels: ticket_entity.labels.clone(),
                    project_names: project_names.to_vec(),
                }) {
                    TicketProjectEnum::Found(project_name) => Some(project_name),
                    TicketProjectEnum::Unknown => None,
                }
            })
        })
        .unwrap_or_default();

    let title = ticket
        .map(|ticket_entity| ticket_entity.summary.clone())
        .or_else(|| {
            pull_request.map(|pull_request_entity| {
                let title = pull_request_entity.title.trim();
                title
                    .strip_prefix(key.0.as_str())
                    .map_or(title, |rest| rest.trim_start_matches([' ', '-', ':', '\u{2013}']))
                    .to_owned()
            })
        })
        .unwrap_or_else(|| key.0.clone());

    let branch = working_copy
        .map(|working_copy_entity| working_copy_entity.branch.clone())
        .or_else(|| pull_request.map(|pull_request_entity| pull_request_entity.source_branch.clone()))
        .or_else(|| local_branch.map(|local_branch_entity| local_branch_entity.name.clone()))
        .unwrap_or_else(|| format!("feature/{}", key.0));

    CardEntity {
        project_folder: project_entities.folder_of(&project),
        project,
        title,
        description: ticket
            .map(|ticket_entity| ticket_entity.description.clone())
            .unwrap_or_default(),
        branch,
        target,
        behind: working_copy.map_or(0, |working_copy_entity| working_copy_entity.behind),
        column,
        state,
        copy: working_copy.map(|working_copy_entity| CardCopyEntity {
            folder: copy_folder(working_copy_entity),
            is_main: working_copy_entity.is_main,
            site_url: site_entities
                .for_folder(&working_copy_entity.path)
                .map(|site_entity| site_entity.url.clone()),
        }),
        databases,
        session: session_entity.map(|session_entity| CardSessionEntity {
            id: session_entity.id.clone(),
            title: session_entity.title.clone(),
            active_at: session_entity.last_activity_at,
        }),
        ticket_url: ticket.map(|ticket_entity| ticket_entity.url.clone()),
        priority: ticket.and_then(|ticket_entity| ticket_entity.priority),
        pull_request_url: pull_request.map(|pull_request_entity| pull_request_entity.url.clone()),
        build_url: builds.as_ref().and_then(BuildStatusEntityCollection::link),
        build_urls: builds
            .as_ref()
            .map(|build_status_entities| {
                build_status_entities
                    .0
                    .iter()
                    .map(|build_status_entity| (build_status_entity.name.clone(), build_status_entity.url.clone()))
                    .collect()
            })
            .unwrap_or_default(),
        pull_request_ref: pull_request
            .filter(|pull_request_entity| pull_request_entity.state == PullRequestStateEnum::Open)
            .map(|pull_request_entity| (pull_request_entity.repository.clone(), pull_request_entity.id)),
        key,
    }
}

/// Logs a source that failed and stands in its empty answer.
fn skipped<T>(source: &str, error: laravel::Error, empty: T) -> T {
    tracing::warn!(source, %error, "board source skipped");
    empty
}

/// Tells for every source the board is built from whether it is set up.
pub struct ListSourcesAction;

impl ListSourcesAction {
    pub fn handle(
        self,
        ticket_repository: &dyn TicketRepository,
        pull_request_repository: &dyn PullRequestRepository,
        worktree_repository: &dyn WorktreeRepository,
        session_repository: &dyn SessionRepository,
    ) -> SourceEntityCollection {
        SourceEntityCollection(vec![
            SourceEntity {
                source: SourceEnum::Jira,
                connected: ticket_repository.is_connected(),
            },
            SourceEntity {
                source: SourceEnum::Bitbucket,
                connected: pull_request_repository.is_connected(),
            },
            SourceEntity {
                source: SourceEnum::Sites,
                connected: worktree_repository.is_connected(),
            },
            SourceEntity {
                source: SourceEnum::Sessions,
                connected: session_repository.is_connected(),
            },
        ])
    }
}
