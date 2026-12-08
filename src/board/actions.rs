use laravel::time::Timestamp;

use crate::board::entities::{
    BoardEntity, CardCopyEntity, CardEntity, CardKey, SourceEntity, SourceEntityCollection, SourceEnum,
};
use crate::board::policies::{
    CardColumnFactsObject, CardColumnPolicy, CardStateFactsObject, CardStatePolicy, CopyFactsObject, ReviewFactsObject,
    TicketProjectEnum, TicketProjectFactsObject, TicketProjectPolicy,
};
use crate::pull_request::entities::{PullRequestEntity, PullRequestEntityCollection, PullRequestStateEnum};
use crate::pull_request::repositories::PullRequestRepository;
use crate::session::entities::{SessionEntity, SessionEntityCollection};
use crate::session::repositories::SessionRepository;
use crate::ticket::entities::{TicketEntity, TicketEntityCollection, TicketKey};
use crate::ticket::repositories::TicketRepository;
use crate::worktree::entities::{ProjectEntityCollection, WorkingCopyEntity, WorkingCopyEntityCollection};
use crate::worktree::repositories::WorktreeRepository;

/// How far back a merged pull request still shows in the done column.
const MERGED_DAYS: i64 = 14;

/// Builds the board from the user's tickets, working copies, pull requests and Claude sessions.
/// A source that fails leaves its part of the board empty.
pub struct BuildBoardAction {
    pub now: Timestamp,
}

/// The pieces that belong to one card, while they are gathered.
struct Gathered<'a> {
    key: CardKey,
    ticket: Option<&'a TicketEntity>,
    working_copy: Option<&'a WorkingCopyEntity>,
    pull_request: Option<&'a PullRequestEntity>,
}

impl BuildBoardAction {
    /// # Errors
    ///
    /// Returns an error when the moment two weeks back cannot be expressed.
    pub async fn handle(
        self,
        ticket_repository: &dyn TicketRepository,
        pull_request_repository: &dyn PullRequestRepository,
        worktree_repository: &dyn WorktreeRepository,
        session_repository: &dyn SessionRepository,
    ) -> laravel::Result<BoardEntity> {
        let merged_since = Timestamp::from_second(self.now.as_second() - MERGED_DAYS * 24 * 60 * 60)?;

        let project_entities = worktree_repository
            .projects()
            .await
            .unwrap_or_else(|error| skipped("projects", error, ProjectEntityCollection(Vec::new())));
        let repositories = project_entities.repositories();
        let (working_copy_entities, pull_request_entities, ticket_entities, session_entities) = tokio::join!(
            worktree_repository.working_copies(&project_entities),
            pull_request_repository.mine(&repositories, merged_since),
            ticket_repository.assigned_open(),
            session_repository.all_open(),
        );
        let working_copy_entities = working_copy_entities
            .unwrap_or_else(|error| skipped("working copies", error, WorkingCopyEntityCollection(Vec::new())));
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
                working_copy: None,
                pull_request: None,
            })
            .collect();

        for working_copy_entity in &working_copy_entities.0 {
            let key = TicketKey::find_in(&working_copy_entity.branch)
                .or_else(|| TicketKey::find_in(&working_copy_entity.name))
                .map_or_else(
                    || CardKey(working_copy_entity.name.clone()),
                    |ticket_key| CardKey(ticket_key.0),
                );
            let gathered_card = gathered_for(&mut gathered, key);
            if gathered_card.working_copy.is_none() {
                gathered_card.working_copy = Some(working_copy_entity);
            }
        }

        for pull_request_entity in &pull_request_entities.0 {
            let key = TicketKey::find_in(&pull_request_entity.source_branch)
                .or_else(|| TicketKey::find_in(&pull_request_entity.title))
                .map_or_else(
                    || CardKey(pull_request_entity.source_branch.clone()),
                    |ticket_key| CardKey(ticket_key.0),
                );
            let gathered_card = gathered_for(&mut gathered, key);
            let replaces = gathered_card.pull_request.is_none_or(|known_pull_request| {
                known_pull_request.state == PullRequestStateEnum::Merged
                    && pull_request_entity.state == PullRequestStateEnum::Open
            });
            if replaces {
                gathered_card.pull_request = Some(pull_request_entity);
            }
        }

        let project_names = project_entities.names();
        let cards = gathered
            .into_iter()
            .map(|gathered_card| {
                // Claude Desktop keeps a session's folder as the project root, so its title's ticket key counts too.
                let session_entity = gathered_card.working_copy.and_then(|working_copy_entity| {
                    session_entities.0.iter().find(|session_entity| {
                        session_entity.project.as_deref() == Some(working_copy_entity.project.as_str())
                            && (session_entity.working_copy.as_deref() == Some(working_copy_entity.name.as_str())
                                || TicketKey::find_in(&session_entity.title)
                                    .is_some_and(|ticket_key| ticket_key.0 == gathered_card.key.0))
                    })
                });
                card(gathered_card, session_entity, &project_entities, &project_names)
            })
            .collect();

        Ok(BoardEntity { cards })
    }
}

/// The gathered card with this key, added at the end when there is none yet.
fn gathered_for<'list, 'a>(gathered: &'list mut Vec<Gathered<'a>>, key: CardKey) -> &'list mut Gathered<'a> {
    let position = gathered
        .iter()
        .position(|gathered_card| gathered_card.key == key)
        .unwrap_or_else(|| {
            gathered.push(Gathered {
                key,
                ticket: None,
                working_copy: None,
                pull_request: None,
            });
            gathered.len() - 1
        });
    &mut gathered[position]
}

fn card(
    gathered_card: Gathered,
    session_entity: Option<&SessionEntity>,
    project_entities: &ProjectEntityCollection,
    project_names: &[String],
) -> CardEntity {
    let Gathered {
        key,
        ticket,
        working_copy,
        pull_request,
    } = gathered_card;

    let column = CardColumnPolicy.decide(CardColumnFactsObject {
        has_open_pull_request: pull_request
            .is_some_and(|pull_request_entity| pull_request_entity.state == PullRequestStateEnum::Open),
        has_merged_pull_request: pull_request
            .is_some_and(|pull_request_entity| pull_request_entity.state == PullRequestStateEnum::Merged),
        has_working_copy: working_copy.is_some(),
    });

    let target = working_copy
        .map(|working_copy_entity| working_copy_entity.target.clone())
        .or_else(|| pull_request.map(|pull_request_entity| pull_request_entity.destination_branch.clone()))
        .unwrap_or_else(|| "master".to_owned());

    let state = CardStatePolicy.decide(CardStateFactsObject {
        column,
        ticket_status: ticket.map(|ticket_entity| ticket_entity.status.clone()),
        review: pull_request
            .filter(|pull_request_entity| pull_request_entity.state == PullRequestStateEnum::Open)
            .map(|pull_request_entity| ReviewFactsObject {
                reviewers: pull_request_entity.reviewers,
                approvals: pull_request_entity.approvals,
                changes_requested: pull_request_entity.changes_requested,
            }),
        copy: working_copy.map(|working_copy_entity| CopyFactsObject {
            has_upstream: working_copy_entity.has_upstream,
            unpushed: working_copy_entity.unpushed,
            ahead_of_target: working_copy_entity.ahead_of_target,
            behind: working_copy_entity.behind,
            changed_files: working_copy_entity.changed_files,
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
        .or_else(|| pull_request.map(|pull_request_entity| pull_request_entity.title.clone()))
        .or_else(|| working_copy.map(|working_copy_entity| working_copy_entity.branch.clone()))
        .unwrap_or_else(|| key.0.clone());

    let branch = working_copy
        .map(|working_copy_entity| working_copy_entity.branch.clone())
        .or_else(|| pull_request.map(|pull_request_entity| pull_request_entity.source_branch.clone()))
        .unwrap_or_else(|| format!("feature/{}", key.0));

    CardEntity {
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
            folder: working_copy_entity.path.to_string_lossy().replace('/', "\\"),
            session_title: session_entity.map(|session_entity| session_entity.title.clone()),
            session_active_at: session_entity.map(|session_entity| session_entity.last_activity_at),
        }),
        ticket_url: ticket.map(|ticket_entity| ticket_entity.url.clone()),
        pull_request_url: pull_request.map(|pull_request_entity| pull_request_entity.url.clone()),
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
