use crate::pull_request::entities::BuildStateEnum;

/// The four columns of the board, left to right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardColumnEnum {
    ToDo,
    Busy,
    PullRequest,
    Done,
}

impl CardColumnEnum {
    pub const ALL: [Self; 4] = [Self::ToDo, Self::Busy, Self::PullRequest, Self::Done];

    pub fn label(self) -> &'static str {
        match self {
            Self::ToDo => "Te doen",
            Self::Busy => "Bezig",
            Self::PullRequest => "Pull request",
            Self::Done => "Klaar",
        }
    }

    /// What an empty column says.
    pub fn empty_label(self) -> &'static str {
        match self {
            Self::ToDo => "Niets te doen",
            Self::Busy => "Niets onderhanden",
            Self::PullRequest => "Geen open pull requests",
            Self::Done => "Nog niets afgerond",
        }
    }

    pub fn tone(self) -> &'static str {
        match self {
            Self::ToDo => "quiet",
            Self::Busy => "gold",
            Self::PullRequest => "blue",
            Self::Done => "green",
        }
    }
}

pub struct CardColumnFactsObject {
    pub has_open_pull_request: bool,
    pub has_merged_pull_request: bool,
    pub has_working_copy: bool,
    pub has_local_branch: bool,
    pub ticket_in_progress: bool,
}

/// Decides the column a card stands in: an open pull request outweighs a merged one, which outweighs
/// work under way. Work is under way when it has a working copy or a local branch, or Jira says so.
pub struct CardColumnPolicy;

impl CardColumnPolicy {
    pub fn decide(&self, facts: CardColumnFactsObject) -> CardColumnEnum {
        if facts.has_open_pull_request {
            CardColumnEnum::PullRequest
        } else if facts.has_merged_pull_request {
            CardColumnEnum::Done
        } else if facts.has_working_copy || facts.has_local_branch || facts.ticket_in_progress {
            CardColumnEnum::Busy
        } else {
            CardColumnEnum::ToDo
        }
    }
}

/// The review of an open pull request.
pub struct ReviewFactsObject {
    /// Whether the pull request is still a draft.
    pub draft: bool,
    pub reviewers: u32,
    pub approvals: u32,
    pub changes_requested: bool,
    /// Whether merging would conflict with the target; `None` when not looked at.
    pub has_conflicts: Option<bool>,
    /// The states of the builds on the last commit; `None` when not looked at.
    pub build_states: Option<Vec<BuildStateEnum>>,
    /// The names of the builds that failed on the last commit, such as `ci/circleci: composer-audit`.
    pub failed_builds: Vec<String>,
    /// The number of comments nobody resolved yet; `None` when not looked at.
    pub open_comments: Option<u32>,
    /// The last review round of the branch; `None` when it had none.
    pub review_round: Option<ReviewRoundFactsObject>,
    /// The last commit of the pull request's branch Bitbucket knows of.
    pub source_commit: Option<String>,
}

/// The last review round of a branch.
pub struct ReviewRoundFactsObject {
    pub reviewed_commit: String,
    pub findings: u32,
}

/// Whether a pull request had a review round, and whether it still covers the branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewRoundEnum {
    Never,
    Current { findings: u32 },
    Outdated { findings: u32 },
}

impl ReviewRoundEnum {
    /// Compares the reviewed commit with the branch's last commit; Bitbucket gives a shortened hash, so one
    /// hash only has to start with the other.
    fn of(review: &ReviewFactsObject) -> Self {
        let Some(review_round) = &review.review_round else {
            return Self::Never;
        };
        let findings = review_round.findings;
        match &review.source_commit {
            Some(source_commit)
                if !source_commit.is_empty()
                    && (review_round.reviewed_commit.starts_with(source_commit.as_str())
                        || source_commit.starts_with(review_round.reviewed_commit.as_str())) =>
            {
                Self::Current { findings }
            }
            _ => Self::Outdated { findings },
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Never => "Nog geen reviewronde".to_owned(),
            Self::Current { findings } => {
                format!(
                    "Reviewronde gehad · {findings} {}",
                    plural(findings, "bevinding", "bevindingen")
                )
            }
            Self::Outdated { .. } => "Nieuwe commits sinds de reviewronde".to_owned(),
        }
    }

    pub fn tone(self) -> &'static str {
        match self {
            Self::Never => "quiet",
            Self::Current { .. } => "green",
            Self::Outdated { .. } => "gold",
        }
    }
}

/// Where the builds on a pull request's last commit stand together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildOutcomeEnum {
    Failed { failed: u32, total: u32 },
    Running,
    Passed { total: u32 },
    Unchecked,
}

impl BuildOutcomeEnum {
    /// Combines the builds: one failure fails them all, one still running keeps them running; no builds give
    /// no outcome.
    fn of(build_states: Option<&[BuildStateEnum]>) -> Option<Self> {
        let Some(build_states) = build_states else {
            return Some(Self::Unchecked);
        };
        if build_states.is_empty() {
            return None;
        }
        let count = |wanted: BuildStateEnum| {
            u32::try_from(build_states.iter().filter(|state| **state == wanted).count()).unwrap_or(u32::MAX)
        };
        let total = u32::try_from(build_states.len()).unwrap_or(u32::MAX);
        Some(match count(BuildStateEnum::Failed) {
            0 if count(BuildStateEnum::Running) > 0 => Self::Running,
            0 => Self::Passed { total },
            failed => Self::Failed { failed, total },
        })
    }

    pub fn label(self) -> String {
        match self {
            Self::Failed { failed, total } => format!("Build faalt · {failed} van {total}"),
            Self::Running => "Build loopt".to_owned(),
            Self::Passed { .. } => "Build geslaagd".to_owned(),
            Self::Unchecked => "Build niet nagekeken".to_owned(),
        }
    }

    pub fn tone(self) -> &'static str {
        match self {
            Self::Failed { .. } => "red",
            Self::Running => "gold",
            Self::Passed { .. } => "green",
            Self::Unchecked => "quiet",
        }
    }
}

/// The git state of a card's working copy.
pub struct CopyFactsObject {
    /// Whether the working copy is the project's own folder.
    pub is_main: bool,
    pub has_upstream: bool,
    pub unpushed: u32,
    pub ahead_of_target: u32,
    pub behind: u32,
    pub changed_files: u32,
}

/// A local branch of a card's ticket in the project's own repository.
pub struct LocalBranchFactsObject {
    pub checked_out: bool,
}

pub struct CardStateFactsObject {
    pub column: CardColumnEnum,
    pub ticket_status: Option<String>,
    pub review: Option<ReviewFactsObject>,
    pub copy: Option<CopyFactsObject>,
    pub local_branch: Option<LocalBranchFactsObject>,
    pub session_running: bool,
    pub target: String,
}

/// What a card's status line says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardStatusEnum {
    Ticket(String),
    ClaudeWorking,
    Changed(u32),
    Unpushed(u32),
    Behind {
        commits: u32,
        target: String,
    },
    Conflicted {
        target: String,
    },
    NothingCommitted,
    Pushed,
    ChangesRequested,
    BuildFailed {
        build: String,
    },
    /// More than one [`CardProblemEnum`] holds; `conflicted` when one of them is a conflict.
    Problems {
        count: u32,
        conflicted: bool,
    },
    OpenComments(u32),
    Draft,
    Approved,
    Reviewing {
        approvals: u32,
        reviewers: u32,
    },
    WithoutReviewers,
    Merged {
        target: String,
    },
}

/// Something on an open pull request that blocks it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardProblemEnum {
    Conflicted { target: String },
    ChangesRequested,
    BuildFailed { build: String },
}

impl CardProblemEnum {
    /// The service the problem comes from.
    pub fn source(&self) -> &'static str {
        match self {
            Self::Conflicted { .. } => "Git",
            Self::ChangesRequested => "Bitbucket",
            Self::BuildFailed { build } if build.starts_with("ci/circleci") => "CircleCI",
            Self::BuildFailed { .. } => "CI",
        }
    }

    pub fn label(&self) -> String {
        match self {
            Self::Conflicted { target } => format!("Conflict met {target}"),
            Self::ChangesRequested => "Wijzigingen gevraagd".to_owned(),
            Self::BuildFailed { build } => format!("{} faalt", build_name(build)),
        }
    }
}

/// The part of a build's name after its service, such as `composer-audit` of `ci/circleci: composer-audit`.
fn build_name(build: &str) -> &str {
    build.rsplit_once(": ").map_or(build, |(_, name)| name)
}

impl CardStatusEnum {
    pub fn label(&self) -> String {
        match self {
            Self::Ticket(status) => status.clone(),
            Self::ClaudeWorking => "Claude is aan het werk".to_owned(),
            Self::Changed(files) => format!("{files} {} gewijzigd", plural(*files, "bestand", "bestanden")),
            Self::Unpushed(commits) => format!("{commits} {} niet gepusht", plural(*commits, "commit", "commits")),
            Self::Behind { commits, target } => format!("{commits} commits achter op {target}"),
            Self::Conflicted { target } => format!("Conflict met {target}"),
            Self::NothingCommitted => "Nog niets gecommit".to_owned(),
            Self::Pushed => "Gepusht · nog geen PR".to_owned(),
            Self::ChangesRequested => "Wijzigingen gevraagd".to_owned(),
            Self::BuildFailed { build } => format!("Build faalt · {}", build_name(build)),
            Self::Problems { count, .. } => format!("{count} problemen"),
            Self::OpenComments(comments) => {
                format!("{comments} open {}", plural(*comments, "opmerking", "opmerkingen"))
            }
            Self::Approved => "Goedgekeurd".to_owned(),
            Self::Reviewing { approvals, reviewers } => format!("{approvals} van {reviewers} goedgekeurd"),
            Self::WithoutReviewers => "Nog geen reviewers".to_owned(),
            Self::Draft => "Concept".to_owned(),
            Self::Merged { target } => format!("Gemerged in {target}"),
        }
    }

    pub fn tone(&self) -> &'static str {
        match self {
            Self::Ticket(_) | Self::NothingCommitted => "quiet",
            Self::ClaudeWorking => "magic",
            Self::Changed(_)
            | Self::Unpushed(_)
            | Self::Pushed
            | Self::Behind { .. }
            | Self::BuildFailed { .. }
            | Self::OpenComments(_)
            | Self::Draft => "gold",
            Self::Reviewing { .. } | Self::WithoutReviewers => "waiting",
            Self::ChangesRequested | Self::Problems { conflicted: false, .. } => "red",
            Self::Conflicted { .. } | Self::Problems { conflicted: true, .. } => "conflict",
            Self::Approved => "ready",
            Self::Merged { .. } => "green",
        }
    }

    /// Where a card stands when the board is sorted by colour, most pressing first: red, then gold, then
    /// blue, with settled and quiet cards last.
    pub fn urgency(&self) -> u8 {
        match self {
            Self::Conflicted { .. } | Self::Problems { .. } => 0,
            Self::ChangesRequested => 1,
            Self::Changed(_)
            | Self::Unpushed(_)
            | Self::Pushed
            | Self::Behind { .. }
            | Self::BuildFailed { .. }
            | Self::OpenComments(_)
            | Self::Draft => 2,
            Self::Approved => 3,
            Self::ClaudeWorking => 4,
            Self::Reviewing { .. } | Self::WithoutReviewers => 5,
            Self::Merged { .. } => 6,
            Self::Ticket(_) | Self::NothingCommitted => 7,
        }
    }
}

/// What has to happen next on a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardNextStepEnum {
    Commit,
    Push,
    Rebase,
    CreatePullRequest,
    ProcessReview,
    FixBuild,
    ResolveComments,
    MarkReady,
    Merge,
    WaitForReview,
    CleanUp,
}

impl CardNextStepEnum {
    pub fn label(self, target: &str) -> String {
        match self {
            Self::Commit => "Wijzigingen committen".to_owned(),
            Self::Push => "Commits pushen".to_owned(),
            Self::Rebase => format!("Rebase op {target}"),
            Self::CreatePullRequest => "PR maken".to_owned(),
            Self::ProcessReview => "Review verwerken".to_owned(),
            Self::FixBuild => "Build repareren".to_owned(),
            Self::ResolveComments => "Opmerkingen nalopen".to_owned(),
            Self::MarkReady => "PR uit concept".to_owned(),
            Self::Merge => "Mergen".to_owned(),
            Self::WaitForReview => "Wacht op review".to_owned(),
            Self::CleanUp => "Werkkopie opruimen".to_owned(),
        }
    }

    pub fn tone(self) -> &'static str {
        match self {
            Self::Commit
            | Self::Push
            | Self::Rebase
            | Self::CreatePullRequest
            | Self::CleanUp
            | Self::FixBuild
            | Self::ResolveComments
            | Self::MarkReady => "gold",
            Self::ProcessReview => "red",
            Self::Merge => "green",
            Self::WaitForReview => "quiet",
        }
    }

    /// Whether the step is the user's to take, rather than someone else's.
    pub fn is_mine(self) -> bool {
        self != Self::WaitForReview
    }

    /// The work a Claude session is started for to take this step.
    pub fn task(self) -> Option<CardTaskEnum> {
        match self {
            Self::Commit => Some(CardTaskEnum::Commit),
            Self::Push => Some(CardTaskEnum::Push),
            Self::Rebase => Some(CardTaskEnum::Rebase),
            Self::CreatePullRequest => Some(CardTaskEnum::CreatePullRequest),
            Self::ProcessReview => Some(CardTaskEnum::ProcessReview),
            Self::FixBuild => Some(CardTaskEnum::FixBuild),
            Self::ResolveComments => Some(CardTaskEnum::ResolveComments),
            Self::Merge => Some(CardTaskEnum::Merge),
            Self::CleanUp => Some(CardTaskEnum::CleanUp),
            Self::WaitForReview | Self::MarkReady => None,
        }
    }
}

/// Work on a card that a Claude session is started for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum CardTaskEnum {
    Summon,
    Work,
    Commit,
    Push,
    Rebase,
    CreatePullRequest,
    ProcessReview,
    Merge,
    CleanUp,
    Review,
    FixBuild,
    ResolveComments,
}

impl CardTaskEnum {
    /// Whether the session runs in the project's own folder rather than in the card's working copy.
    pub fn runs_in_project(self) -> bool {
        matches!(self, Self::Summon | Self::CleanUp)
    }
}

/// One line in the branch section of an open card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardCheckEnum {
    Changed(u32),
    Unpushed(u32),
    AllPushed,
    NeverPushed,
    Behind { commits: u32, target: String },
    UpToDate { target: String },
    PullRequestOpen { approvals: u32, reviewers: u32 },
    Conflicted { target: String },
    ConflictsUnchecked,
    NoMergeConflicts,
    Build(BuildOutcomeEnum),
    OpenComments(u32),
    ReviewRound(ReviewRoundEnum),
    NoPullRequest,
    Merged { target: String },
    CheckedOutInProject,
    LocalBranch,
}

impl CardCheckEnum {
    pub fn label(&self) -> String {
        match self {
            Self::Changed(files) => format!("{files} {} gewijzigd", plural(*files, "bestand", "bestanden")),
            Self::Unpushed(commits) => format!("{commits} {} niet gepusht", plural(*commits, "commit", "commits")),
            Self::AllPushed => "Alles gepusht".to_owned(),
            Self::NeverPushed => "Nog nooit gepusht".to_owned(),
            Self::Behind { commits, target } => format!("{commits} commits achter op {target}"),
            Self::UpToDate { target } => format!("Bij met {target}"),
            Self::PullRequestOpen { approvals, reviewers } => {
                format!("Pull request open · {approvals} van {reviewers} goedgekeurd")
            }
            Self::Conflicted { target } => format!("Conflict met {target}"),
            Self::ConflictsUnchecked => "Conflicten niet nagekeken".to_owned(),
            Self::NoMergeConflicts => "Geen conflicten".to_owned(),
            Self::Build(outcome) => outcome.label(),
            Self::OpenComments(comments) => {
                format!("{comments} open {}", plural(*comments, "opmerking", "opmerkingen"))
            }
            Self::ReviewRound(review_round) => review_round.label(),
            Self::NoPullRequest => "Nog geen pull request".to_owned(),
            Self::Merged { target } => format!("Gemerged in {target}"),
            Self::CheckedOutInProject => "Uitgecheckt in de projectmap".to_owned(),
            Self::LocalBranch => "Branch staat lokaal".to_owned(),
        }
    }

    pub fn tone(&self) -> &'static str {
        match self {
            Self::CheckedOutInProject | Self::LocalBranch => "blue",
            Self::Changed(_) | Self::Behind { .. } => "gold",
            Self::Unpushed(_) | Self::PullRequestOpen { .. } => "blue",
            Self::Conflicted { .. } => "red",
            Self::Build(outcome) => outcome.tone(),
            Self::OpenComments(_) => "gold",
            Self::ReviewRound(review_round) => review_round.tone(),
            Self::AllPushed | Self::UpToDate { .. } | Self::Merged { .. } | Self::NoMergeConflicts => "green",
            Self::NeverPushed | Self::NoPullRequest | Self::ConflictsUnchecked => "quiet",
        }
    }

    pub fn action(&self) -> &'static str {
        match self {
            Self::Changed(_) => "Commit",
            Self::Unpushed(_) | Self::NeverPushed => "Push",
            Self::Behind { .. } | Self::Conflicted { .. } => "Rebase",
            Self::PullRequestOpen { .. } => "Open op Bitbucket",
            Self::Build(BuildOutcomeEnum::Unchecked) => "",
            Self::Build(_) => "Open in CircleCI",
            Self::OpenComments(_) => "Nalopen en resolven",
            Self::ReviewRound(ReviewRoundEnum::Current { .. }) => "",
            Self::ReviewRound(_) => "Start reviewronde",
            Self::NoPullRequest => "Maak pull request",
            Self::AllPushed
            | Self::UpToDate { .. }
            | Self::Merged { .. }
            | Self::CheckedOutInProject
            | Self::ConflictsUnchecked
            | Self::NoMergeConflicts => "",
            Self::LocalBranch => "Werkkopie oproepen",
        }
    }

    /// The work a Claude session is started for from this check's button.
    pub fn task(&self) -> Option<CardTaskEnum> {
        match self {
            Self::Changed(_) => Some(CardTaskEnum::Commit),
            Self::Unpushed(_) | Self::NeverPushed => Some(CardTaskEnum::Push),
            Self::Behind { .. } | Self::Conflicted { .. } => Some(CardTaskEnum::Rebase),
            Self::NoPullRequest => Some(CardTaskEnum::CreatePullRequest),
            Self::OpenComments(_) => Some(CardTaskEnum::ResolveComments),
            Self::ReviewRound(ReviewRoundEnum::Current { .. }) => None,
            Self::ReviewRound(_) => Some(CardTaskEnum::Review),
            Self::LocalBranch => Some(CardTaskEnum::Summon),
            Self::PullRequestOpen { .. }
            | Self::Build(_)
            | Self::ConflictsUnchecked
            | Self::NoMergeConflicts
            | Self::AllPushed
            | Self::UpToDate { .. }
            | Self::Merged { .. }
            | Self::CheckedOutInProject => None,
        }
    }
}

pub struct CardStateDecisionObject {
    pub status: CardStatusEnum,
    pub next: Option<CardNextStepEnum>,
    pub checks: Vec<CardCheckEnum>,
    /// What blocks the open pull request, most pressing first.
    pub problems: Vec<CardProblemEnum>,
}

/// Decides what a card's status line says, what has to happen next and which checks its branch shows.
/// A merged pull request outweighs everything, an open one outweighs the working copy, and a running
/// Claude session outweighs the working copy's status line. On an open pull request a conflict with the
/// target outweighs its review. When more than one problem blocks the pull request, the status counts them
/// and the next step takes on the most pressing one.
pub struct CardStatePolicy;

impl CardStatePolicy {
    pub fn decide(&self, facts: CardStateFactsObject) -> CardStateDecisionObject {
        let checks = checks(&facts);
        let (status, next) = match (facts.column, &facts.review, &facts.copy) {
            (CardColumnEnum::Done, _, copy) => (
                CardStatusEnum::Merged {
                    target: facts.target.clone(),
                },
                copy.as_ref()
                    .filter(|copy| !copy.is_main)
                    .map(|_| CardNextStepEnum::CleanUp),
            ),
            (CardColumnEnum::PullRequest, Some(review), _) => {
                if review.has_conflicts == Some(true) {
                    (
                        CardStatusEnum::Conflicted {
                            target: facts.target.clone(),
                        },
                        Some(CardNextStepEnum::Rebase),
                    )
                } else if review.changes_requested {
                    (CardStatusEnum::ChangesRequested, Some(CardNextStepEnum::ProcessReview))
                } else if matches!(
                    BuildOutcomeEnum::of(review.build_states.as_deref()),
                    Some(BuildOutcomeEnum::Failed { .. })
                ) {
                    (
                        CardStatusEnum::BuildFailed {
                            build: review.failed_builds.first().cloned().unwrap_or_default(),
                        },
                        Some(CardNextStepEnum::FixBuild),
                    )
                } else if let Some(comments) = review.open_comments.filter(|comments| *comments > 0) {
                    (
                        CardStatusEnum::OpenComments(comments),
                        Some(CardNextStepEnum::ResolveComments),
                    )
                } else if review.draft {
                    (CardStatusEnum::Draft, Some(CardNextStepEnum::MarkReady))
                } else if review.reviewers == 0 {
                    (CardStatusEnum::WithoutReviewers, Some(CardNextStepEnum::WaitForReview))
                } else if review.approvals >= review.reviewers {
                    (CardStatusEnum::Approved, Some(CardNextStepEnum::Merge))
                } else {
                    (
                        CardStatusEnum::Reviewing {
                            approvals: review.approvals,
                            reviewers: review.reviewers,
                        },
                        Some(CardNextStepEnum::WaitForReview),
                    )
                }
            }
            (_, _, Some(copy)) => {
                let (status, next) = if copy.changed_files > 0 {
                    (
                        CardStatusEnum::Changed(copy.changed_files),
                        Some(CardNextStepEnum::Commit),
                    )
                } else if copy.unpushed > 0 {
                    (CardStatusEnum::Unpushed(copy.unpushed), Some(CardNextStepEnum::Push))
                } else if copy.behind > 0 && copy.ahead_of_target > 0 {
                    (
                        CardStatusEnum::Behind {
                            commits: copy.behind,
                            target: facts.target.clone(),
                        },
                        Some(CardNextStepEnum::Rebase),
                    )
                } else if copy.ahead_of_target > 0 {
                    (CardStatusEnum::Pushed, Some(CardNextStepEnum::CreatePullRequest))
                } else {
                    (CardStatusEnum::NothingCommitted, None)
                };
                if facts.session_running {
                    (CardStatusEnum::ClaudeWorking, next)
                } else {
                    (status, next)
                }
            }
            (_, _, None) => (
                CardStatusEnum::Ticket(facts.ticket_status.clone().unwrap_or_default()),
                None,
            ),
        };
        let problems: Vec<CardProblemEnum> = match (facts.column, &facts.review) {
            (CardColumnEnum::PullRequest, Some(review)) => (review.has_conflicts == Some(true))
                .then(|| CardProblemEnum::Conflicted {
                    target: facts.target.clone(),
                })
                .into_iter()
                .chain(review.changes_requested.then_some(CardProblemEnum::ChangesRequested))
                .chain(
                    review
                        .failed_builds
                        .iter()
                        .map(|build| CardProblemEnum::BuildFailed { build: build.clone() }),
                )
                .collect(),
            _ => Vec::new(),
        };
        let status = if problems.len() > 1 {
            CardStatusEnum::Problems {
                count: u32::try_from(problems.len()).unwrap_or(u32::MAX),
                conflicted: matches!(problems.first(), Some(CardProblemEnum::Conflicted { .. })),
            }
        } else {
            status
        };
        CardStateDecisionObject {
            status,
            next,
            checks,
            problems,
        }
    }
}

/// The checks of a card's branch: its working copy, how it stands against the target, and its pull request.
fn checks(facts: &CardStateFactsObject) -> Vec<CardCheckEnum> {
    let mut checks = Vec::new();
    match (&facts.copy, &facts.local_branch) {
        (Some(copy), _) if copy.is_main => checks.push(CardCheckEnum::CheckedOutInProject),
        (None, Some(_)) => checks.push(CardCheckEnum::LocalBranch),
        _ => {}
    }
    if let Some(copy) = &facts.copy {
        if copy.changed_files > 0 {
            checks.push(CardCheckEnum::Changed(copy.changed_files));
        }
        checks.push(if copy.unpushed > 0 {
            CardCheckEnum::Unpushed(copy.unpushed)
        } else if copy.has_upstream {
            CardCheckEnum::AllPushed
        } else {
            CardCheckEnum::NeverPushed
        });
        checks.push(if copy.behind > 0 {
            CardCheckEnum::Behind {
                commits: copy.behind,
                target: facts.target.clone(),
            }
        } else {
            CardCheckEnum::UpToDate {
                target: facts.target.clone(),
            }
        });
    }
    match (facts.column, &facts.review) {
        (CardColumnEnum::Done, _) => checks.push(CardCheckEnum::Merged {
            target: facts.target.clone(),
        }),
        (CardColumnEnum::PullRequest, Some(review)) => {
            checks.push(CardCheckEnum::PullRequestOpen {
                approvals: review.approvals,
                reviewers: review.reviewers,
            });
            checks.push(match review.has_conflicts {
                Some(true) => CardCheckEnum::Conflicted {
                    target: facts.target.clone(),
                },
                Some(false) => CardCheckEnum::NoMergeConflicts,
                None => CardCheckEnum::ConflictsUnchecked,
            });
            if let Some(outcome) = BuildOutcomeEnum::of(review.build_states.as_deref()) {
                checks.push(CardCheckEnum::Build(outcome));
            }
            if let Some(comments) = review.open_comments.filter(|comments| *comments > 0) {
                checks.push(CardCheckEnum::OpenComments(comments));
            }
            checks.push(CardCheckEnum::ReviewRound(ReviewRoundEnum::of(review)));
        }
        _ if facts.copy.is_some() => checks.push(CardCheckEnum::NoPullRequest),
        _ => {}
    }
    checks
}

fn plural(count: u32, one: &'static str, more: &'static str) -> &'static str {
    if count == 1 { one } else { more }
}

pub struct TicketProjectFactsObject {
    pub labels: Vec<String>,
    pub project_names: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TicketProjectEnum {
    Found(String),
    Unknown,
}

/// Decides which project a ticket without a branch belongs to, by its Jira labels: a label matches a project
/// whose name starts with it, a trailing "portal" left off; of several matches the shortest name wins.
pub struct TicketProjectPolicy;

impl TicketProjectPolicy {
    pub fn decide(&self, facts: TicketProjectFactsObject) -> TicketProjectEnum {
        let simple = |text: &str| -> String {
            text.chars()
                .filter(char::is_ascii_alphanumeric)
                .collect::<String>()
                .to_ascii_lowercase()
        };
        for label in &facts.labels {
            let wanted = simple(label);
            let wanted = wanted.strip_suffix("portal").unwrap_or(&wanted).to_owned();
            if wanted.is_empty() {
                continue;
            }
            let mut matches: Vec<&String> = facts
                .project_names
                .iter()
                .filter(|project_name| {
                    let first_part = project_name.split(['.', '-', '_']).next().unwrap_or_default();
                    simple(first_part) == wanted || simple(project_name) == wanted
                })
                .collect();
            matches.sort_by_key(|project_name| project_name.len());
            match matches.as_slice() {
                [only] => return TicketProjectEnum::Found((*only).clone()),
                [shortest, next, ..] if shortest.len() < next.len() => {
                    return TicketProjectEnum::Found((*shortest).clone());
                }
                _ => {}
            }
        }
        TicketProjectEnum::Unknown
    }
}

/// What a summoning brings to disk: a working copy of its own, or the branch in the project's folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum SummonKindEnum {
    Copy,
    Branch,
}

/// Something a new working copy gets besides its branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum SummonOptionEnum {
    Env,
    AiRules,
    LocalSettings,
    Composer,
    Npm,
    StorageLink,
    HerdLink,
    HerdSettings,
}

impl SummonOptionEnum {
    pub const ALL: [Self; 8] = [
        Self::Env,
        Self::AiRules,
        Self::LocalSettings,
        Self::Composer,
        Self::Npm,
        Self::StorageLink,
        Self::HerdLink,
        Self::HerdSettings,
    ];

    /// The heading the option sits under on the summon page.
    pub fn group(self) -> &'static str {
        match self {
            Self::Env | Self::AiRules | Self::LocalSettings => "Instellingen uit je project",
            Self::Composer | Self::Npm | Self::StorageLink => "Pakketten en build",
            Self::HerdLink | Self::HerdSettings => "Herd",
        }
    }

    /// The files and folders in the project folder the option copies or needs; empty when it needs none.
    pub fn sources(self) -> &'static [&'static str] {
        match self {
            Self::Env => &[".env", ".env.testing"],
            Self::AiRules => &[".ai"],
            Self::LocalSettings => &["CLAUDE.local.md", "auth.json"],
            Self::Composer => &["composer.json"],
            Self::Npm => &["package.json"],
            Self::StorageLink => &["artisan"],
            Self::HerdLink => &[],
            Self::HerdSettings => &["herd.yml"],
        }
    }

    /// The option's name on the summon page; `files` are the sources the project has.
    pub fn label(self, files: &[&str]) -> String {
        match self {
            Self::Env | Self::LocalSettings => files.join(" en "),
            Self::AiRules => ".ai/ met de rules".to_owned(),
            Self::Composer => "composer install".to_owned(),
            Self::Npm => "npm ci en npm run build".to_owned(),
            Self::StorageLink => "storage:link".to_owned(),
            Self::HerdLink => "Site koppelen".to_owned(),
            Self::HerdSettings => "PHP-versie en https uit herd.yml".to_owned(),
        }
    }

    /// The line the option adds to the prompt; `site` is the name Herd serves the copy under, `files` are
    /// the sources the project has.
    pub fn instruction(self, site: &str, files: &[&str]) -> String {
        match self {
            Self::Env | Self::LocalSettings => format!("Kopieer {} uit de projectmap.", files.join(" en ")),
            Self::AiRules => "Kopieer de map .ai/ met de rules.".to_owned(),
            Self::Composer => "Draai composer install.".to_owned(),
            Self::Npm => "Draai npm ci en npm run build.".to_owned(),
            Self::StorageLink => "Draai php artisan storage:link.".to_owned(),
            Self::HerdLink => format!("Koppel de map in Herd als {site}."),
            Self::HerdSettings => "Zet de PHP-versie en https zoals herd.yml ze vraagt.".to_owned(),
        }
    }
}

/// What is known about one summon option in the card's project folder.
pub struct SummonOptionFactsObject {
    pub option: SummonOptionEnum,
    /// Those of the option's sources that exist in the project folder; `None` when the folder was not
    /// looked at.
    pub present_sources: Option<Vec<&'static str>>,
}

/// Whether the summon page offers an option, and with which of its sources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SummonOptionDecisionEnum {
    /// The project has what the option needs; it names these sources.
    Offered(Vec<&'static str>),
    /// The project has none of the option's sources.
    Absent,
    /// The project folder was not looked at; the option names every source it can have.
    Unchecked,
}

impl SummonOptionDecisionEnum {
    /// The sources the option names when offered; `None` when it is not offered.
    pub fn files(&self, option: SummonOptionEnum) -> Option<Vec<&'static str>> {
        match self {
            Self::Offered(files) => Some(files.clone()),
            Self::Absent => None,
            Self::Unchecked => Some(option.sources().to_vec()),
        }
    }
}

/// Decides whether a summon option fits the project: an option that needs sources is offered only when the
/// project has at least one of them.
pub struct SummonOptionPolicy;

impl SummonOptionPolicy {
    pub fn decide(&self, facts: SummonOptionFactsObject) -> SummonOptionDecisionEnum {
        match facts.present_sources {
            None => SummonOptionDecisionEnum::Unchecked,
            Some(present_sources) if present_sources.is_empty() && !facts.option.sources().is_empty() => {
                SummonOptionDecisionEnum::Absent
            }
            Some(present_sources) => SummonOptionDecisionEnum::Offered(present_sources),
        }
    }
}

/// Something of a ticket's work on disk or on Bitbucket that a clean-up can remove.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum CleanUpItemEnum {
    Copy,
    Site,
    LocalBranch,
    RemoteBranch,
    Databases,
}

/// What is known about one thing a clean-up can remove.
pub struct CleanUpItemFactsObject {
    pub item: CleanUpItemEnum,
    pub changed_files: u32,
    pub unpushed: u32,
    pub never_pushed: bool,
    /// Whether the branch is checked out in the project's own folder.
    pub checked_out_in_project: bool,
    pub pull_request_open: bool,
    /// The branch the work was merged into; `None` when it is not merged.
    pub merged_into: Option<String>,
}

/// Whether removing a thing is safe, and if not, what it would cost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CleanUpItemDecisionEnum {
    Safe,
    Merged { target: String },
    Uncommitted(u32),
    Unpushed(u32),
    NeverPushed,
    CheckedOutInProject,
    PullRequestOpen,
    NotMerged,
}

impl CleanUpItemDecisionEnum {
    /// The warning beside the item; empty when it is safe.
    pub fn label(&self) -> String {
        match self {
            Self::Safe => String::new(),
            Self::Merged { target } => format!("Gemerged in {target}"),
            Self::Uncommitted(files) => format!("{files} {} niet gecommit", plural(*files, "bestand", "bestanden")),
            Self::Unpushed(commits) => format!("{commits} {} niet gepusht", plural(*commits, "commit", "commits")),
            Self::NeverPushed => "Nooit gepusht: dit is de enige kopie".to_owned(),
            Self::CheckedOutInProject => "Uitgecheckt in de projectmap".to_owned(),
            Self::PullRequestOpen => "De pull request is nog open: niet gemerged, niet live".to_owned(),
            Self::NotMerged => "Niet gemerged".to_owned(),
        }
    }

    pub fn tone(&self) -> &'static str {
        match self {
            Self::Safe => "quiet",
            Self::Merged { .. } => "green",
            Self::Uncommitted(_) | Self::Unpushed(_) | Self::CheckedOutInProject | Self::NotMerged => "gold",
            Self::NeverPushed | Self::PullRequestOpen => "red",
        }
    }

    /// Whether the item is chosen when the clean-up page opens: only what loses no work.
    pub fn chosen(&self) -> bool {
        matches!(self, Self::Safe | Self::Merged { .. })
    }
}

/// Decides whether removing one thing of a ticket's work loses anything: uncommitted files in the copy,
/// unpushed commits on the local branch, or a remote branch whose pull request is not merged.
pub struct CleanUpItemPolicy;

impl CleanUpItemPolicy {
    pub fn decide(&self, facts: CleanUpItemFactsObject) -> CleanUpItemDecisionEnum {
        match facts.item {
            CleanUpItemEnum::Copy if facts.changed_files > 0 => {
                CleanUpItemDecisionEnum::Uncommitted(facts.changed_files)
            }
            CleanUpItemEnum::Copy | CleanUpItemEnum::Site => CleanUpItemDecisionEnum::Safe,
            CleanUpItemEnum::LocalBranch if facts.checked_out_in_project => {
                CleanUpItemDecisionEnum::CheckedOutInProject
            }
            CleanUpItemEnum::LocalBranch if facts.never_pushed => CleanUpItemDecisionEnum::NeverPushed,
            CleanUpItemEnum::LocalBranch if facts.unpushed > 0 => CleanUpItemDecisionEnum::Unpushed(facts.unpushed),
            CleanUpItemEnum::LocalBranch => match facts.merged_into {
                Some(target) => CleanUpItemDecisionEnum::Merged { target },
                None => CleanUpItemDecisionEnum::Safe,
            },
            CleanUpItemEnum::RemoteBranch if facts.pull_request_open => CleanUpItemDecisionEnum::PullRequestOpen,
            CleanUpItemEnum::RemoteBranch | CleanUpItemEnum::Databases => match facts.merged_into {
                Some(target) => CleanUpItemDecisionEnum::Merged { target },
                None => CleanUpItemDecisionEnum::NotMerged,
            },
        }
    }
}
