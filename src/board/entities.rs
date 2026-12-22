use laravel::time::Timestamp;
use serde::Serialize;

use crate::archive::entities::{CardArchiveEntityCollection, CardArchiveView};
use crate::board::policies::{
    BuildOutcomeEnum, CardCheckEnum, CardColumnEnum, CardNextStepEnum, CardProblemEnum, CardStateDecisionObject,
    CardStatusEnum, CardTaskEnum, CleanUpItemDecisionEnum, CleanUpItemEnum, CleanUpItemFactsObject, CleanUpItemPolicy,
    ReviewRoundEnum, SummonKindEnum, SummonOptionDecisionEnum, SummonOptionEnum,
};
use crate::database::entities::{DatabaseEntity, DatabaseKey, DatabaseServer};
use crate::labels::age_label;
use crate::pull_request::entities::PullRequestId;
use crate::session::entities::SessionId;
use crate::ticket::entities::TicketPriorityEnum;
use crate::worktree::entities::RepositorySlug;

/// A card's key: its ticket key, or the working copy's or branch's name when no ticket is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardKey(pub String);

/// A card's working copy on disk.
pub struct CardCopyEntity {
    pub folder: String,
    /// Whether the working copy is the project's own folder.
    pub is_main: bool,
    /// The address Herd serves the working copy at.
    pub site_url: Option<String>,
}

/// The Claude session that works on a card.
pub struct CardSessionEntity {
    pub id: SessionId,
    pub title: String,
    pub active_at: Timestamp,
}

/// One piece of work on the board: a ticket, its branch, working copy and pull request together.
pub struct CardEntity {
    pub key: CardKey,
    pub project: String,
    pub title: String,
    pub description: String,
    pub branch: String,
    pub target: String,
    pub behind: u32,
    pub column: CardColumnEnum,
    pub state: CardStateDecisionObject,
    pub copy: Option<CardCopyEntity>,
    /// The project's own folder, when the card's project is known.
    pub project_folder: Option<String>,
    /// The databases of the card's working copy, and those named with its ticket's code.
    pub databases: Vec<DatabaseEntity>,
    pub session: Option<CardSessionEntity>,
    pub ticket_url: Option<String>,
    pub priority: Option<TicketPriorityEnum>,
    pub pull_request_url: Option<String>,
    /// The CI page of the pull request's builds, a failed one first.
    pub build_url: Option<String>,
    /// The CI page of each build on the pull request's last commit, by the build's name.
    pub build_urls: Vec<(String, String)>,
    /// The open pull request's repository and number.
    pub pull_request_ref: Option<(RepositorySlug, PullRequestId)>,
}

/// A working copy in a `.worktrees` folder that belongs to no card on the board.
pub struct LooseCopyEntity {
    pub project: String,
    pub name: String,
    pub branch: String,
    pub folder: String,
    /// The project's own folder.
    pub project_folder: Option<String>,
    /// The address Herd serves the working copy at, when it has a site.
    pub site_url: Option<String>,
    /// The databases the working copy names or names with its code.
    pub databases: Vec<DatabaseEntity>,
    pub state: CardStateDecisionObject,
}

#[derive(Default)]
pub struct BoardEntity {
    /// Whether the board comes from a build; before the first build after a start it is empty.
    pub built: bool,
    pub cards: Vec<CardEntity>,
    pub loose_copies: Vec<LooseCopyEntity>,
    /// Databases named with a ticket's code whose working copy and card are gone.
    pub loose_databases: Vec<(String, DatabaseEntity)>,
    /// Test databases of no project and no working copy.
    pub loose_test_databases: Vec<DatabaseEntity>,
}

/// A database of no working copy and no card, at the bottom of the board.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LooseDatabaseView {
    pub key: String,
    pub name: String,
    pub server: String,
    pub megabytes: u64,
    /// Whether it is a test database rather than one named with a ticket's code.
    pub test: bool,
    /// Whether it is chosen when the board opens.
    pub chosen: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LooseCopyView {
    pub project: String,
    pub name: String,
    pub branch: String,
    pub folder: String,
    pub status: String,
    pub tone: &'static str,
    /// The clean-up page of this working copy.
    pub clean_up_url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnView {
    pub name: &'static str,
    pub tone: &'static str,
    pub empty: &'static str,
    pub cards: Vec<CardView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardView {
    pub key: String,
    pub project: String,
    pub title: String,
    pub status: String,
    pub tone: &'static str,
    /// The card's place when the board is sorted by colour; lower is more pressing.
    pub urgency: u8,
    /// The project's own folder, where the branch is checked out when the card has no working copy.
    pub project_folder: Option<String>,
    pub branch: String,
    pub target: String,
    pub copy: Option<CopyView>,
    pub checks: Vec<CheckView>,
    pub description: String,
    pub next: Option<NextView>,
    pub ticket_url: Option<String>,
    pub pull_request_url: Option<String>,
    pub claude: ClaudeLaunchView,
    /// Whether the card offers a summoning; nothing of its work is on disk yet.
    pub summon: bool,
    /// Whether a working copy can be summoned at all, from the card's panel.
    pub can_summon: bool,
    pub priority: Option<PriorityView>,
    pub clean_up: Option<ClaudeLaunchView>,
    pub review: Option<ClaudeLaunchView>,
    pub session: Option<String>,
    pub session_id: Option<String>,
    pub session_age: Option<String>,
    pub archive: Option<CardArchiveView>,
    pub signals: Vec<SignalView>,
    /// What blocks the pull request, when more than one thing does; the status counts them.
    pub problems: Vec<ProblemView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemView {
    pub source: &'static str,
    pub label: String,
    pub url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyView {
    pub folder: String,
    pub is_main: bool,
    pub site_url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckView {
    pub label: String,
    pub tone: &'static str,
    pub action: &'static str,
    pub href: Option<String>,
    pub claude: Option<ClaudeLaunchView>,
}

/// The Jira priority of a card's ticket.
#[derive(Serialize)]
pub struct PriorityView {
    /// From 5 for the highest priority down to 1 for the lowest.
    pub level: u8,
    pub label: &'static str,
}

/// A problem on a card besides its status, shown as a small mark at the bottom of the card.
#[derive(Serialize)]
pub struct SignalView {
    pub icon: &'static str,
    /// The short text beside the icon, such as a count; empty when the icon says enough.
    pub text: String,
    pub label: String,
    /// `gold` when the problem is the user's to take on, `quiet` when it only needs noticing.
    pub tone: &'static str,
    pub url: Option<String>,
    /// The Claude task the mark starts when clicked.
    pub task: Option<CardTaskEnum>,
}

/// A prepared prompt and the Claude Desktop link that opens a new session with it, unsent. Hexcode opens
/// the link itself, so it stays on the server. `task` names the card's work it is for; a loose copy's
/// clean-up has none. `prompt` goes into the card's own session; the link's prompt opens a new session and
/// ends by asking Claude to name it with the `sessienaam` skill.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaudeLaunchView {
    pub prompt: String,
    #[serde(skip)]
    pub url: String,
    pub task: Option<CardTaskEnum>,
}

impl ClaudeLaunchView {
    fn new(prompt: String, folder: Option<&str>, task: Option<CardTaskEnum>) -> Self {
        let new_session_prompt = format!("{prompt}\n\nGeef de sessie eerst een naam met de skill sessienaam.");
        let mut url = format!("claude://code/new?q={}", urlencoding::encode(&new_session_prompt));
        if let Some(folder) = folder {
            url.push_str("&folder=");
            url.push_str(&urlencoding::encode(folder));
        }
        Self { prompt, url, task }
    }
}

/// What has to happen next on a card, and whether that is up to the user or to someone else.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NextView {
    pub label: String,
    pub tone: &'static str,
    pub mine: bool,
    pub claude: Option<ClaudeLaunchView>,
    /// The page the step is taken on, for a step outside Claude.
    pub url: Option<String>,
}

impl CardEntity {
    /// Whether a working copy can be summoned: the card has none yet and its work is not merged.
    pub fn can_summon(&self) -> bool {
        self.copy.is_none() && self.column != CardColumnEnum::Done
    }

    /// Whether the card itself offers a summoning: nothing of its work is on disk yet.
    pub fn offers_summon(&self) -> bool {
        self.can_summon() && !self.state.checks.contains(&CardCheckEnum::LocalBranch)
    }

    /// Whether the card has work to review: a working copy, a local branch or a pull request.
    pub fn can_review(&self) -> bool {
        self.copy.is_some()
            || self.pull_request_url.is_some()
            || self.state.checks.contains(&CardCheckEnum::LocalBranch)
    }

    /// Whether the next step on this card is the user's.
    pub fn waits_on_me(&self) -> bool {
        self.state.next.is_some_and(|next_step| next_step.is_mine())
    }

    /// The folder the card's work lies in: its working copy, or else its project's folder.
    pub fn folder(&self) -> Option<&str> {
        self.copy
            .as_ref()
            .map(|copy_entity| copy_entity.folder.as_str())
            .or(self.project_folder.as_deref())
    }

    /// The prompt that starts a Claude session on this task for this card.
    pub fn prompt(&self, task: CardTaskEnum) -> String {
        let mut context = vec![format!("{} · {}", self.key.0, self.title)];
        if let Some(ticket_url) = &self.ticket_url {
            context.push(format!("Ticket: {ticket_url}"));
        }
        if let Some(pull_request_url) = &self.pull_request_url {
            context.push(format!("Pull request: {pull_request_url}"));
        }
        context.push(format!("Branch: {} (doel: {})", self.branch, self.target));

        let branch = &self.branch;
        let target = &self.target;
        let instruction = match task {
            CardTaskEnum::Summon => {
                return format!(
                    "/werkkopie-maken Maak een werkkopie voor dit ticket op branch {branch}.

{}",
                    context.join(
                        "
"
                    )
                );
            }
            CardTaskEnum::Work => "Pak dit ticket op.".to_owned(),
            CardTaskEnum::Commit => "Bekijk de wijzigingen in deze werkkopie en stel een commit voor.".to_owned(),
            CardTaskEnum::Push => format!("Push {branch} naar origin."),
            CardTaskEnum::Rebase => format!(
                "Rebase {branch} op origin/{target}. Los conflicten op en laat zien wat je hebt gedaan voordat je iets pusht."
            ),
            CardTaskEnum::CreatePullRequest => format!("Maak een pull request van {branch} naar {target}."),
            CardTaskEnum::ProcessReview => "Verwerk de review op de pull request.".to_owned(),
            CardTaskEnum::Merge => format!("Merge de pull request naar {target}."),
            CardTaskEnum::Review => {
                return format!(
                    "/review-ronde Review {branch} tegen origin/{target}.\n\n{}",
                    context.join("\n")
                );
            }
            CardTaskEnum::FixBuild => format!(
                "De CircleCI-build van {branch} faalt{}. Zoek uit welke stap faalt en waarom, los het op in de code en laat zien wat je hebt gedaan voordat je iets pusht.",
                self.build_url
                    .as_deref()
                    .map_or_else(String::new, |build_url| format!(": {build_url}"))
            ),
            CardTaskEnum::ResolveComments => match &self.pull_request_ref {
                Some((repository, pull_request_id)) => {
                    let api = laravel::url::to("/api");
                    format!(
                        "Loop de openstaande opmerkingen op de pull request na.\n\n\
                         1. Haal ze op: curl -s \"{api}/open-opmerkingen?workspace={workspace}&repository={slug}&pull_request={id}\"\n\
                         2. Kijk per opmerking in de code van {branch} of hij verwerkt is.\n\
                         3. Verwerkt: resolve hem met curl -s -X POST {api}/opgeloste-opmerkingen -H \"Content-Type: application/json\" -d '{{\"workspace\":\"{workspace}\",\"repository\":\"{slug}\",\"pull_request\":{id},\"comment\":ID}}'\n\
                         4. Niet verwerkt: laat hem open.\n\n\
                         Geef aan het eind per opmerking wat je deed en wat er nog moet gebeuren.",
                        workspace = repository.workspace,
                        slug = repository.slug,
                        id = pull_request_id.0,
                    )
                }
                None => "Loop de openstaande opmerkingen op de pull request na.".to_owned(),
            },
            CardTaskEnum::CleanUp => format!(
                "Ruim de werkkopie {} op, en de lokale branch {branch} als die gemerged is. Controleer eerst dat er niets ongecommit of ongepusht is.",
                self.copy
                    .as_ref()
                    .map_or("van dit ticket", |copy_entity| copy_entity.folder.as_str())
            ),
        };
        format!("{}\n\n{instruction}", context.join("\n"))
    }

    /// The problems on the card its status does not already name, the user's own first, at most three.
    fn signals(&self) -> Vec<SignalView> {
        let status = &self.state.status;
        let mut signals: Vec<SignalView> = self
            .state
            .checks
            .iter()
            .filter_map(|check| match check {
                CardCheckEnum::OpenComments(comments) if !matches!(status, CardStatusEnum::OpenComments(_)) => {
                    Some(SignalView {
                        icon: "session",
                        text: comments.to_string(),
                        label: check.label(),
                        tone: "gold",
                        url: None,
                        task: None,
                    })
                }
                CardCheckEnum::ReviewRound(
                    review_round @ (ReviewRoundEnum::Never | ReviewRoundEnum::Outdated { .. }),
                ) => Some(SignalView {
                    icon: "star",
                    text: String::new(),
                    label: review_round.label(),
                    tone: if *review_round == ReviewRoundEnum::Never {
                        "invite"
                    } else {
                        "invite-stale"
                    },
                    url: None,
                    task: Some(CardTaskEnum::Review),
                }),
                CardCheckEnum::Behind { commits, .. } if !matches!(status, CardStatusEnum::Behind { .. }) => {
                    Some(SignalView {
                        icon: "board",
                        text: format!("↓{commits}"),
                        label: check.label(),
                        tone: "gold",
                        url: None,
                        task: None,
                    })
                }
                _ => None,
            })
            .collect();
        signals.sort_by_key(|signal_view| signal_view.tone != "gold");
        signals.truncate(3);
        signals
    }

    /// The prompt and Claude Desktop link for a task, in the folder the task runs in.
    pub fn launch_view(&self, task: CardTaskEnum) -> ClaudeLaunchView {
        let copy_folder = self.copy.as_ref().map(|copy_entity| copy_entity.folder.as_str());
        let folder = if task.runs_in_project() {
            self.project_folder.as_deref().or(copy_folder)
        } else {
            copy_folder.or(self.project_folder.as_deref())
        };
        ClaudeLaunchView::new(self.prompt(task), folder, Some(task))
    }

    /// The task the card's main Claude button starts: the user's next step, a summoning, or the ticket itself.
    pub fn main_task(&self) -> CardTaskEnum {
        self.state
            .next
            .filter(|next_step| next_step.is_mine())
            .and_then(|next_step| next_step.task())
            .unwrap_or(if self.can_summon() {
                CardTaskEnum::Summon
            } else {
                CardTaskEnum::Work
            })
    }

    pub fn to_view(&self, now: Timestamp, card_archive_entities: &CardArchiveEntityCollection) -> CardView {
        CardView {
            signals: self.signals(),
            problems: if self.state.problems.len() > 1 {
                self.state
                    .problems
                    .iter()
                    .map(|problem| ProblemView {
                        source: problem.source(),
                        label: problem.label(),
                        url: match problem {
                            CardProblemEnum::Conflicted { .. } => None,
                            CardProblemEnum::ChangesRequested => self.pull_request_url.clone(),
                            CardProblemEnum::BuildFailed { build } => self
                                .build_urls
                                .iter()
                                .find(|(name, _)| name == build)
                                .map(|(_, url)| url.clone()),
                        },
                    })
                    .collect()
            } else {
                Vec::new()
            },
            archive: card_archive_entities
                .of(&self.key)
                .map(|card_archive_entity| card_archive_entity.to_view()),
            key: self.key.0.clone(),
            project: self.project.clone(),
            title: self.title.clone(),
            status: self.state.status.label(),
            tone: self.state.status.tone(),
            urgency: self.state.status.urgency(),
            priority: self.priority.map(|priority| PriorityView {
                level: priority.level(),
                label: priority.label(),
            }),
            branch: self.branch.clone(),
            target: self.target.clone(),
            project_folder: self.project_folder.clone(),
            copy: self.copy.as_ref().map(|copy_entity| CopyView {
                folder: copy_entity.folder.clone(),
                is_main: copy_entity.is_main,
                site_url: copy_entity.site_url.clone(),
            }),
            session: self.session.as_ref().map(|session_entity| session_entity.title.clone()),
            session_id: self.session.as_ref().map(|session_entity| session_entity.id.0.clone()),
            session_age: self
                .session
                .as_ref()
                .map(|session_entity| age_label(session_entity.active_at, now)),
            checks: self
                .state
                .checks
                .iter()
                .map(|check| CheckView {
                    label: check.label(),
                    tone: check.tone(),
                    action: check.action(),
                    href: match check {
                        CardCheckEnum::PullRequestOpen { .. } => self.pull_request_url.clone(),
                        CardCheckEnum::Build(outcome) if *outcome != BuildOutcomeEnum::Unchecked => {
                            self.build_url.clone()
                        }
                        _ => None,
                    },
                    claude: check.task().map(|task| self.launch_view(task)),
                })
                .collect(),
            description: self.description.clone(),
            next: self.state.next.map(|next_step| NextView {
                label: next_step.label(&self.target),
                tone: next_step.tone(),
                mine: next_step.is_mine(),
                claude: next_step.task().map(|task| self.launch_view(task)),
                url: (next_step == CardNextStepEnum::MarkReady)
                    .then(|| self.pull_request_url.clone())
                    .flatten(),
            }),
            ticket_url: self.ticket_url.clone(),
            pull_request_url: self.pull_request_url.clone(),
            claude: self.launch_view(self.main_task()),
            summon: self.offers_summon(),
            can_summon: self.can_summon(),
            review: self.can_review().then(|| self.launch_view(CardTaskEnum::Review)),
            clean_up: self
                .copy
                .as_ref()
                .filter(|copy_entity| !copy_entity.is_main)
                .map(|_| self.launch_view(CardTaskEnum::CleanUp)),
        }
    }
}

impl LooseCopyEntity {
    /// Everything of this working copy a clean-up can remove, each with what removing it would cost.
    fn clean_up_items(&self) -> Vec<CleanUpItemView> {
        clean_up_item_views(
            &self.state.checks,
            Some((self.folder.as_str(), self.site_url.as_deref())),
            &self.branch,
            true,
            true,
            &self.databases,
        )
    }

    fn clean_up_heading(&self) -> String {
        format!(
            "Ruim van de losse werkkopie {} ({}) precies dit op, en niets anders:",
            self.name, self.project
        )
    }

    fn context(&self) -> Vec<String> {
        vec![
            format!("Werkkopie: {}", self.folder),
            format!("Branch: {}", self.branch),
        ]
    }

    pub fn clean_up_page_view(&self) -> CleanUpPageView {
        CleanUpPageView {
            key: self.name.clone(),
            project: self.project.clone(),
            title: self.branch.clone(),
            heading: self.clean_up_heading(),
            closing: CardEntity::clean_up_closing(),
            context: self.context(),
            items: self.clean_up_items(),
            session_id: None,
            session: None,
            found: "Gevonden voor deze werkkopie",
            nothing_found: "Er staat niets van deze werkkopie op je schijf of op Bitbucket.",
            loose_copy: Some(self.name.clone()),
        }
    }

    /// The Claude session that removes the chosen things of this working copy, in the project's folder.
    pub fn clean_up_launch_view(&self, items: &[CleanUpItemEnum]) -> ClaudeLaunchView {
        let chosen: Vec<String> = self
            .clean_up_items()
            .into_iter()
            .filter(|item_view| items.contains(&item_view.item))
            .map(|item_view| format!("- {}", item_view.instruction))
            .collect();
        let prompt = format!(
            "{}\n{}\n\n{}\n\n{}",
            self.clean_up_heading(),
            chosen.join("\n"),
            CardEntity::clean_up_closing(),
            self.context().join("\n")
        );
        ClaudeLaunchView::new(prompt, self.project_folder.as_deref(), None)
    }
}

/// The Claude session that removes the chosen things of several cards' work at once, in the project's folder
/// when all cards share one.
pub fn bundled_clean_up_launch_view(chosen: &[(&CardEntity, &[CleanUpItemEnum])]) -> ClaudeLaunchView {
    let parts: Vec<String> = chosen
        .iter()
        .filter_map(|(card_entity, items)| card_entity.clean_up_part(items))
        .collect();
    let prompt = format!("{}\n\n{}", parts.join("\n\n"), CardEntity::clean_up_closing());
    let folders: Vec<Option<&str>> = chosen
        .iter()
        .map(|(card_entity, _)| card_entity.project_folder.as_deref())
        .collect();
    let shared_folder = folders
        .first()
        .copied()
        .flatten()
        .filter(|first| folders.iter().all(|folder| *folder == Some(*first)));
    ClaudeLaunchView::new(prompt, shared_folder, None)
}

impl BoardEntity {
    /// The number of cards on the board, archived ones left out, whose next step is the user's.
    pub fn waiting_on_me(&self, card_archive_entities: &CardArchiveEntityCollection) -> usize {
        self.cards
            .iter()
            .filter(|card_entity| card_entity.waits_on_me() && !card_archive_entities.is_archived(&card_entity.key))
            .count()
    }

    /// The loose databases, those with a ticket's code first and chosen, then the loose test databases.
    pub fn loose_databases_view(&self) -> Vec<LooseDatabaseView> {
        let view = |database_entity: &DatabaseEntity, test: bool| LooseDatabaseView {
            key: database_entity.key().0,
            name: database_entity.name.0.clone(),
            server: database_entity.server.address(),
            megabytes: database_entity.megabytes,
            test,
            chosen: !test,
        };
        self.loose_databases
            .iter()
            .map(|(_, database_entity)| view(database_entity, false))
            .chain(
                self.loose_test_databases
                    .iter()
                    .map(|database_entity| view(database_entity, true)),
            )
            .collect()
    }

    /// The Claude session that drops these loose databases; `None` when nothing is chosen or a chosen
    /// database is not one of the board's loose databases.
    pub fn loose_database_clean_up_launch_view(&self, chosen: &[DatabaseKey]) -> Option<ClaudeLaunchView> {
        let loose: Vec<&DatabaseEntity> = self
            .loose_databases
            .iter()
            .map(|(_, database)| database)
            .chain(&self.loose_test_databases)
            .collect();
        let databases: Vec<DatabaseEntity> = chosen
            .iter()
            .map(|database_key| {
                loose
                    .iter()
                    .find(|database_entity| database_entity.key() == *database_key)
                    .map(|database_entity| (*database_entity).clone())
            })
            .collect::<Option<_>>()?;
        if databases.is_empty() {
            return None;
        }
        let prompt = format!(
            "Ruim precies deze losse databases op, en niets anders:\n- {}\n\nGeen werkkopie gebruikt ze nog. Noem eerst per database de tabellen en hun aantal rijen, en vraag of hij weg mag.",
            databases_instruction(&databases)
        );
        Some(ClaudeLaunchView::new(prompt, None, None))
    }

    pub fn loose_copies_view(&self) -> Vec<LooseCopyView> {
        self.loose_copies
            .iter()
            .map(|loose_copy_entity| LooseCopyView {
                project: loose_copy_entity.project.clone(),
                name: loose_copy_entity.name.clone(),
                branch: loose_copy_entity.branch.clone(),
                folder: loose_copy_entity.folder.clone(),
                status: loose_copy_entity.state.status.label(),
                tone: loose_copy_entity.state.status.tone(),
                clean_up_url: format!(
                    "/opgeruimde-kopieen/create?project={}&name={}",
                    urlencoding::encode(&loose_copy_entity.project),
                    urlencoding::encode(&loose_copy_entity.name)
                ),
            })
            .collect()
    }

    pub fn to_view(&self, now: Timestamp, card_archive_entities: &CardArchiveEntityCollection) -> Vec<ColumnView> {
        CardColumnEnum::ALL
            .into_iter()
            .map(|column| ColumnView {
                name: column.label(),
                tone: column.tone(),
                empty: column.empty_label(),
                cards: self
                    .cards
                    .iter()
                    .filter(|card_entity| card_entity.column == column)
                    .map(|card_entity| card_entity.to_view(now, card_archive_entities))
                    .collect(),
            })
            .collect()
    }
}

/// A source the board is built from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceEnum {
    Jira,
    Bitbucket,
    Sites,
    Sessions,
}

impl SourceEnum {
    pub fn label(self) -> &'static str {
        match self {
            Self::Jira => "Jira",
            Self::Bitbucket => "Bitbucket",
            Self::Sites => "Sites",
            Self::Sessions => "Sessies",
        }
    }
}

/// A source and whether it is set up.
pub struct SourceEntity {
    pub source: SourceEnum,
    pub connected: bool,
}

pub struct SourceEntityCollection(pub Vec<SourceEntity>);

/// The last round of fetching from every source the board is built from.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchView {
    pub updated: String,
    pub every_seconds: u32,
    pub sources: Vec<SourceView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceView {
    pub name: &'static str,
    pub connected: bool,
}

impl SourceEntity {
    pub fn to_view(&self) -> SourceView {
        SourceView {
            name: self.source.label(),
            connected: self.connected,
        }
    }
}

impl SourceEntityCollection {
    pub fn to_view(&self) -> Vec<SourceView> {
        self.0.iter().map(SourceEntity::to_view).collect()
    }
}

/// The summon page of a card: what can be brought to disk, and the pieces its prompt is built from.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummonPageView {
    pub key: String,
    pub project: String,
    pub title: String,
    pub branch: String,
    /// Whether the branch is the branch of an open pull request.
    pub from_pull_request: bool,
    /// Whether the branch already exists on disk.
    pub branch_exists: bool,
    pub site: String,
    pub copy_heading: String,
    pub branch_prompt: String,
    pub context: Vec<String>,
    pub options: Vec<SummonOptionView>,
    /// The ticket's most recent Claude session, which gets the prompt when there is one.
    pub session_id: Option<String>,
    pub session: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummonOptionView {
    pub option: SummonOptionEnum,
    pub group: &'static str,
    pub label: String,
    pub instruction: String,
}

/// The clean-up page of a card: everything of its work that was found, with what removing it would cost.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanUpPageView {
    pub key: String,
    pub project: String,
    pub title: String,
    pub heading: String,
    pub closing: String,
    pub context: Vec<String>,
    pub items: Vec<CleanUpItemView>,
    /// The ticket's most recent Claude session, which gets the prompt when there is one.
    pub session_id: Option<String>,
    pub session: Option<String>,
    /// The heading above what was found, and the line shown when nothing was.
    pub found: &'static str,
    pub nothing_found: &'static str,
    /// The folder name of the loose working copy this page is for; `None` on a card's page.
    pub loose_copy: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanUpItemView {
    pub item: CleanUpItemEnum,
    pub label: &'static str,
    pub name: String,
    pub warning: String,
    pub tone: &'static str,
    pub chosen: bool,
    pub instruction: String,
}

/// Everything a clean-up can remove of one piece of work, each with what removing it would cost: the working copy
/// (its folder and site address) when there is one, the branch on disk, and the branch on origin when it can be
/// there.
fn clean_up_item_views(
    checks: &[CardCheckEnum],
    copy: Option<(&str, Option<&str>)>,
    branch: &str,
    branch_on_disk: bool,
    branch_can_be_on_remote: bool,
    databases: &[DatabaseEntity],
) -> Vec<CleanUpItemView> {
    let count = |pick: fn(&CardCheckEnum) -> Option<u32>| checks.iter().find_map(pick).unwrap_or(0);
    let changed_files = count(|check| match check {
        CardCheckEnum::Changed(files) => Some(*files),
        _ => None,
    });
    let unpushed = count(|check| match check {
        CardCheckEnum::Unpushed(commits) => Some(*commits),
        _ => None,
    });
    let merged_into = checks.iter().find_map(|check| match check {
        CardCheckEnum::Merged { target } => Some(target.clone()),
        _ => None,
    });
    let pull_request_open = checks
        .iter()
        .any(|check| matches!(check, CardCheckEnum::PullRequestOpen { .. }));
    let never_pushed = checks.contains(&CardCheckEnum::NeverPushed);
    let checked_out_in_project = checks.contains(&CardCheckEnum::CheckedOutInProject);

    let mut found: Vec<(CleanUpItemEnum, &'static str, String, String)> = Vec::new();
    if let Some((folder, site_url)) = copy {
        found.push((
            CleanUpItemEnum::Copy,
            "Werkkopie",
            folder.to_owned(),
            format!("de werkkopie {folder} (git worktree remove)"),
        ));
        if let Some(site_url) = site_url {
            let host = site_url
                .split("://")
                .nth(1)
                .unwrap_or(site_url)
                .trim_end_matches('/')
                .to_owned();
            let name = host.trim_end_matches(".test").to_owned();
            found.push((
                CleanUpItemEnum::Site,
                "Herd-site",
                host,
                format!("de Herd-site {name} (herd unlink {name})"),
            ));
        }
    }
    if branch_on_disk {
        found.push((
            CleanUpItemEnum::LocalBranch,
            "Lokale branch",
            branch.to_owned(),
            format!("de lokale branch {branch}"),
        ));
    }
    if branch_can_be_on_remote && !never_pushed {
        found.push((
            CleanUpItemEnum::RemoteBranch,
            "Branch op Bitbucket",
            format!("origin/{branch}"),
            format!("de branch {branch} op origin"),
        ));
    }
    if !databases.is_empty() {
        found.push((
            CleanUpItemEnum::Databases,
            if databases.len() == 1 { "Database" } else { "Databases" },
            databases_summary(databases),
            databases_instruction(databases),
        ));
    }

    found
        .into_iter()
        .map(|(item, label, name, instruction)| {
            let decision: CleanUpItemDecisionEnum = CleanUpItemPolicy.decide(CleanUpItemFactsObject {
                item,
                changed_files,
                unpushed,
                never_pushed,
                checked_out_in_project,
                pull_request_open,
                merged_into: merged_into.clone(),
            });
            CleanUpItemView {
                item,
                label,
                name,
                warning: decision.label(),
                tone: decision.tone(),
                chosen: decision.chosen(),
                instruction,
            }
        })
        .collect()
}

impl CardEntity {
    /// The name Herd serves a new working copy of this card under.
    fn site_name(&self) -> String {
        format!("{}.{}", self.branch.replace('/', "-").to_lowercase(), self.project)
    }

    fn context(&self) -> Vec<String> {
        let mut context = vec![format!("{} · {}", self.key.0, self.title)];
        if let Some(ticket_url) = &self.ticket_url {
            context.push(format!("Ticket: {ticket_url}"));
        }
        if let Some(pull_request_url) = &self.pull_request_url {
            context.push(format!("Pull request: {pull_request_url}"));
        }
        context
    }

    fn copy_heading(&self) -> String {
        let branch = &self.branch;
        if self.pull_request_url.is_some() {
            format!("/werkkopie-maken Maak een werkkopie voor dit ticket op de branch van de pull request, {branch}.")
        } else {
            format!("/werkkopie-maken Maak een werkkopie voor dit ticket op branch {branch}.")
        }
    }

    fn branch_prompt(&self) -> String {
        let branch = &self.branch;
        let folder = self.project_folder.as_deref().unwrap_or("de projectmap");
        format!(
            "Check de branch {branch} uit in {folder}; maak geen werkkopie. Bestaat de branch nog niet, maak hem dan met --no-track vanaf de basisbranch die de regels van het project noemen.\nKijk eerst of de projectmap gewijzigde bestanden heeft, en vraag dan wat daarmee moet."
        )
    }

    pub fn summon_page_view(
        &self,
        option_decisions: &[(SummonOptionEnum, SummonOptionDecisionEnum)],
    ) -> SummonPageView {
        let site = self.site_name();
        SummonPageView {
            key: self.key.0.clone(),
            project: self.project.clone(),
            title: self.title.clone(),
            branch: self.branch.clone(),
            from_pull_request: self.pull_request_url.is_some(),
            branch_exists: self.state.checks.contains(&CardCheckEnum::LocalBranch),
            copy_heading: self.copy_heading(),
            branch_prompt: self.branch_prompt(),
            context: self.context(),
            options: option_decisions
                .iter()
                .filter_map(|(option, option_decision)| {
                    let files = option_decision.files(*option)?;
                    Some(SummonOptionView {
                        option: *option,
                        group: option.group(),
                        label: option.label(&files),
                        instruction: option.instruction(&site, &files),
                    })
                })
                .collect(),
            site,
            session_id: self.session.as_ref().map(|session_entity| session_entity.id.0.clone()),
            session: self.session.as_ref().map(|session_entity| session_entity.title.clone()),
        }
    }

    /// The Claude session that summons this card's work as chosen on the summon page, in the project's folder.
    /// Options the project has no sources for stay out of the prompt.
    pub fn summon_launch_view(
        &self,
        kind: SummonKindEnum,
        options: &[SummonOptionEnum],
        option_decisions: &[(SummonOptionEnum, SummonOptionDecisionEnum)],
    ) -> ClaudeLaunchView {
        let context = self.context().join("\n");
        let prompt = match kind {
            SummonKindEnum::Branch => format!("{}\n\n{context}", self.branch_prompt()),
            SummonKindEnum::Copy => {
                let site = self.site_name();
                let lines = |chosen: bool| -> Vec<String> {
                    option_decisions
                        .iter()
                        .filter(|(option, _)| options.contains(option) == chosen)
                        .filter_map(|(option, option_decision)| {
                            let files = option_decision.files(*option)?;
                            Some(format!("- {}", option.instruction(&site, &files)))
                        })
                        .collect()
                };
                let mut prompt = format!("{}\n\nDoe:\n{}", self.copy_heading(), lines(true).join("\n"));
                let skipped = lines(false);
                if !skipped.is_empty() {
                    prompt.push_str(&format!("\n\nSla over:\n{}", skipped.join("\n")));
                }
                format!("{prompt}\n\n{context}")
            }
        };
        ClaudeLaunchView::new(prompt, self.project_folder.as_deref(), Some(CardTaskEnum::Summon))
    }

    /// Everything of the card's work a clean-up can remove, each with what removing it would cost.
    fn clean_up_items(&self) -> Vec<CleanUpItemView> {
        let branch_on_disk = self.copy.is_some() || self.state.checks.contains(&CardCheckEnum::LocalBranch);
        let copy = self.copy.as_ref().filter(|copy_entity| !copy_entity.is_main);
        clean_up_item_views(
            &self.state.checks,
            copy.map(|copy_entity| (copy_entity.folder.as_str(), copy_entity.site_url.as_deref())),
            &self.branch,
            branch_on_disk,
            self.pull_request_url.is_some() || branch_on_disk,
            &self.databases,
        )
    }

    fn clean_up_heading(&self) -> String {
        format!("Ruim voor ticket {} precies dit op, en niets anders:", self.key.0)
    }

    fn clean_up_closing() -> String {
        "Kijk eerst wat er nog niet gecommit of gepusht is, en vraag per punt of het weg mag.".to_owned()
    }

    pub fn clean_up_page_view(&self) -> CleanUpPageView {
        CleanUpPageView {
            key: self.key.0.clone(),
            project: self.project.clone(),
            title: self.title.clone(),
            heading: self.clean_up_heading(),
            closing: Self::clean_up_closing(),
            context: self.context(),
            items: self.clean_up_items(),
            session_id: self.session.as_ref().map(|session_entity| session_entity.id.0.clone()),
            session: self.session.as_ref().map(|session_entity| session_entity.title.clone()),
            found: "Gevonden voor dit ticket",
            nothing_found: "Er staat niets van dit ticket op je schijf of op Bitbucket.",
            loose_copy: None,
        }
    }

    /// The card's part of a bundled clean-up prompt: its heading, the chosen things and its context; `None`
    /// when nothing of it was chosen.
    fn clean_up_part(&self, items: &[CleanUpItemEnum]) -> Option<String> {
        let chosen: Vec<String> = self
            .clean_up_items()
            .into_iter()
            .filter(|item_view| items.contains(&item_view.item))
            .map(|item_view| format!("- {}", item_view.instruction))
            .collect();
        if chosen.is_empty() {
            return None;
        }
        Some(format!(
            "{}\n{}\n\n{}",
            self.clean_up_heading(),
            chosen.join("\n"),
            self.context().join("\n")
        ))
    }

    /// The Claude session that removes the chosen things of the card's work, in the project's folder.
    pub fn clean_up_launch_view(&self, items: &[CleanUpItemEnum]) -> ClaudeLaunchView {
        let chosen: Vec<String> = self
            .clean_up_items()
            .into_iter()
            .filter(|item_view| items.contains(&item_view.item))
            .map(|item_view| format!("- {}", item_view.instruction))
            .collect();
        let prompt = format!(
            "{}\n{}\n\n{}\n\n{}",
            self.clean_up_heading(),
            chosen.join("\n"),
            Self::clean_up_closing(),
            self.context().join("\n")
        );
        ClaudeLaunchView::new(prompt, self.project_folder.as_deref(), Some(CardTaskEnum::CleanUp))
    }
}

/// The databases in a line: one by name, more by their number, each with the space they take together.
fn databases_summary(databases: &[DatabaseEntity]) -> String {
    let megabytes: u64 = databases.iter().map(|database_entity| database_entity.megabytes).sum();
    match databases {
        [database_entity] => format!("{} · {megabytes} MB", database_entity.name.0),
        _ => format!("{} databases · {megabytes} MB", databases.len()),
    }
}

/// The clean-up instruction for databases: every name, per server, dropped one by one.
pub fn databases_instruction(databases: &[DatabaseEntity]) -> String {
    let mut servers: Vec<&DatabaseServer> = databases
        .iter()
        .map(|database_entity| &database_entity.server)
        .collect();
    servers.sort();
    servers.dedup();
    servers
        .into_iter()
        .map(|server| {
            let names: Vec<String> = databases
                .iter()
                .filter(|database_entity| &database_entity.server == server)
                .map(|database_entity| format!("`{}`", database_entity.name.0))
                .collect();
            format!(
                "de {} op {}: {} (DROP DATABASE per naam; de inloggegevens staan in de .env van het project)",
                if names.len() == 1 { "database" } else { "databases" },
                server.address(),
                names.join(", ")
            )
        })
        .collect::<Vec<String>>()
        .join("; ")
}
