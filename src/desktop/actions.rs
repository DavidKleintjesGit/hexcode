use crate::board::policies::{SummonOptionDecisionEnum, SummonOptionEnum, SummonOptionFactsObject, SummonOptionPolicy};
use crate::worktree::repositories::WorktreeRepository;
use std::path::Path;

use laravel::time::Timestamp;

use crate::board::actions::{BoardSourcesObject, ShowBoardAction};
use crate::board::entities::{
    CardEntity, CardKey, CleanUpPageView, LooseCopyEntity, SummonPageView, bundled_clean_up_launch_view,
};
use crate::desktop::objects::{
    BundledCleanUpObject, BundledCleanUpPageObject, ClaudeStartObject, CleanUpObject, LooseCopyCleanUpObject,
    LooseCopyObject, LooseDatabaseCleanUpObject, SessionOpeningObject, SummonObject,
};
use crate::desktop::repositories::DesktopRepository;
use crate::session::entities::SessionId;
use crate::session::repositories::SessionRepository;

/// Opens the folder a card's work lies in.
pub struct OpenCardFolderAction {
    pub key: CardKey,
    pub now: Timestamp,
}

impl OpenCardFolderAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card or the card has no folder, and an error when the
    /// board cannot be built or Explorer cannot be started.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let folder = board_entity
            .cards
            .iter()
            .find(|card_entity| card_entity.key == self.key)
            .and_then(|card_entity| card_entity.folder())
            .ok_or_else(|| laravel::abort(404))?;
        desktop_repository.open_folder(Path::new(folder)).await
    }
}

/// Opens the folder a card's work lies in in GitKraken.
pub struct OpenCardInGitClientAction {
    pub key: CardKey,
    pub now: Timestamp,
}

impl OpenCardInGitClientAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card or the card has no folder, and an error when the
    /// board cannot be built or GitKraken cannot be started.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let folder = board_entity
            .cards
            .iter()
            .find(|card_entity| card_entity.key == self.key)
            .and_then(|card_entity| card_entity.folder())
            .ok_or_else(|| laravel::abort(404))?;
        desktop_repository.open_in_git_client(Path::new(folder)).await
    }
}

/// Opens the folder a card's work lies in as a project in PhpStorm.
pub struct OpenCardInEditorAction {
    pub key: CardKey,
    pub now: Timestamp,
}

impl OpenCardInEditorAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card or the card has no folder, and an error when the
    /// board cannot be built or PhpStorm cannot be started.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let folder = board_entity
            .cards
            .iter()
            .find(|card_entity| card_entity.key == self.key)
            .and_then(|card_entity| card_entity.folder())
            .ok_or_else(|| laravel::abort(404))?;
        desktop_repository.open_in_editor(Path::new(folder)).await
    }
}

/// Starts a new Claude Desktop session for a card's work, with its prompt filled in and unsent.
pub struct StartClaudeAction {
    pub claude_start_object: ClaudeStartObject,
    pub now: Timestamp,
}

impl StartClaudeAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card, and an error when the board cannot be built or the
    /// link cannot be handed to Windows.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let card_entity = board_entity
            .cards
            .iter()
            .find(|card_entity| card_entity.key == self.claude_start_object.key)
            .ok_or_else(|| laravel::abort(404))?;
        let launch_view = card_entity.launch_view(self.claude_start_object.task);
        desktop_repository.open_claude_link(&launch_view.url).await
    }
}

/// Builds the clean-up page of a loose working copy.
pub struct ShowLooseCopyCleanUpPageAction {
    pub loose_copy_object: LooseCopyObject,
    pub now: Timestamp,
}

impl ShowLooseCopyCleanUpPageAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such loose copy, and an error when the board cannot be built.
    pub async fn handle(self, board_sources: BoardSourcesObject<'_>) -> laravel::Result<CleanUpPageView> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        Ok(find_loose_copy(&board_entity.loose_copies, &self.loose_copy_object)?.clean_up_page_view())
    }
}

/// Starts a new Claude Desktop session that removes what was chosen of a loose working copy, with its prompt
/// unsent.
pub struct StartLooseCopyCleanUpAction {
    pub loose_copy_clean_up_object: LooseCopyCleanUpObject,
    pub now: Timestamp,
}

impl StartLooseCopyCleanUpAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such loose copy, and an error when the board cannot be built or
    /// the link cannot be handed to Windows.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let loose_copy_entity =
            find_loose_copy(&board_entity.loose_copies, &self.loose_copy_clean_up_object.loose_copy)?;
        desktop_repository
            .open_claude_link(
                &loose_copy_entity
                    .clean_up_launch_view(&self.loose_copy_clean_up_object.items)
                    .url,
            )
            .await
    }
}

/// Starts a new Claude Desktop session that drops the chosen loose databases, with its prompt unsent. Only
/// databases the board lists as loose can be chosen.
pub struct StartLooseDatabaseCleanUpAction {
    pub loose_database_clean_up_object: LooseDatabaseCleanUpObject,
    pub now: Timestamp,
}

impl StartLooseDatabaseCleanUpAction {
    /// # Errors
    ///
    /// Returns a 404 when nothing is chosen or a chosen database is not a loose database on the board, and
    /// an error when the board cannot be built or the link cannot be handed to Windows.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let launch_view = board_entity
            .loose_database_clean_up_launch_view(&self.loose_database_clean_up_object.databases)
            .ok_or_else(|| laravel::abort(404))?;
        desktop_repository.open_claude_link(&launch_view.url).await
    }
}

/// Finds a loose working copy on the board by its project and folder name.
fn find_loose_copy<'a>(
    loose_copy_entities: &'a [LooseCopyEntity],
    loose_copy_object: &LooseCopyObject,
) -> laravel::Result<&'a LooseCopyEntity> {
    loose_copy_entities
        .iter()
        .find(|loose_copy_entity| {
            loose_copy_entity.project == loose_copy_object.project && loose_copy_entity.name == loose_copy_object.name
        })
        .ok_or_else(|| laravel::abort(404))
}

/// Opens a Code session in Claude Desktop, with a prompt in its message box when one is given.
pub struct OpenSessionAction {
    pub session_id: SessionId,
    pub session_opening_object: SessionOpeningObject,
}

impl OpenSessionAction {
    /// # Errors
    ///
    /// Returns a 404 when no open session has this id or Claude Desktop recorded no CLI session for it,
    /// and an error when the sessions cannot be read or the Claude CLI fails.
    pub async fn handle(
        self,
        session_repository: &dyn SessionRepository,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let session_entities = session_repository.all_open().await?;
        let session_entity = session_entities
            .0
            .iter()
            .find(|session_entity| session_entity.id == self.session_id)
            .ok_or_else(|| laravel::abort(404))?;
        desktop_repository.open_session(&session_entity.id).await?;
        if let Some(prompt) = &self.session_opening_object.prompt {
            desktop_repository.paste_into_claude(prompt).await?;
        }
        Ok(())
    }
}

/// Shows what a card's work can be summoned as.
pub struct ShowSummonPageAction {
    pub key: CardKey,
    pub now: Timestamp,
}

impl ShowSummonPageAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card, and an error when the board cannot be built.
    pub async fn handle(self, board_sources: BoardSourcesObject<'_>) -> laravel::Result<SummonPageView> {
        let worktree_repository = board_sources.worktree_repository;
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let card_entity = find_card(&board_entity.cards, &self.key)?;
        let option_decisions = summon_option_decisions(worktree_repository, card_entity).await?;
        Ok(card_entity.summon_page_view(&option_decisions))
    }
}

/// Shows everything of a card's work a clean-up can remove.
pub struct ShowCleanUpPageAction {
    pub key: CardKey,
    pub now: Timestamp,
}

impl ShowCleanUpPageAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card, and an error when the board cannot be built.
    pub async fn handle(self, board_sources: BoardSourcesObject<'_>) -> laravel::Result<CleanUpPageView> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let card_entity = find_card(&board_entity.cards, &self.key)?;
        Ok(card_entity.clean_up_page_view())
    }
}

/// Decides for every summon option whether the card's project has what it needs, looking in the project folder.
async fn summon_option_decisions(
    worktree_repository: &dyn WorktreeRepository,
    card_entity: &CardEntity,
) -> laravel::Result<Vec<(SummonOptionEnum, SummonOptionDecisionEnum)>> {
    let all_sources: Vec<&'static str> = SummonOptionEnum::ALL
        .iter()
        .flat_map(|option| option.sources().iter().copied())
        .collect();
    let present_names = match card_entity.project_folder.as_deref() {
        Some(project_folder) => Some(
            worktree_repository
                .present_entries(Path::new(project_folder), &all_sources)
                .await?,
        ),
        None => None,
    };
    Ok(SummonOptionEnum::ALL
        .iter()
        .map(|option| {
            let present_sources = present_names.as_ref().map(|names| {
                option
                    .sources()
                    .iter()
                    .copied()
                    .filter(|source| names.contains(source))
                    .collect()
            });
            (
                *option,
                SummonOptionPolicy.decide(SummonOptionFactsObject {
                    option: *option,
                    present_sources,
                }),
            )
        })
        .collect())
}

/// Finds a card among the board's cards by its key.
fn find_card<'a>(card_entities: &'a [CardEntity], key: &CardKey) -> laravel::Result<&'a CardEntity> {
    card_entities
        .iter()
        .find(|card_entity| &card_entity.key == key)
        .ok_or_else(|| laravel::abort(404))
}

/// Starts a new Claude Desktop session that summons a card's work as chosen, with its prompt unsent.
pub struct StartSummonAction {
    pub summon_object: SummonObject,
    pub now: Timestamp,
}

impl StartSummonAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card, and an error when the board cannot be built or the
    /// link cannot be handed to Windows.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let worktree_repository = board_sources.worktree_repository;
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let card_entity = find_card(&board_entity.cards, &self.summon_object.key)?;
        let option_decisions = summon_option_decisions(worktree_repository, card_entity).await?;
        let launch_view =
            card_entity.summon_launch_view(self.summon_object.kind, &self.summon_object.options, &option_decisions);
        desktop_repository.open_claude_link(&launch_view.url).await
    }
}

/// Starts a new Claude Desktop session that removes the chosen things of a card's work, with its prompt unsent.
pub struct StartCleanUpAction {
    pub clean_up_object: CleanUpObject,
    pub now: Timestamp,
}

impl StartCleanUpAction {
    /// # Errors
    ///
    /// Returns a 404 when the board has no such card, and an error when the board cannot be built or the
    /// link cannot be handed to Windows.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let card_entity = find_card(&board_entity.cards, &self.clean_up_object.key)?;
        let launch_view = card_entity.clean_up_launch_view(&self.clean_up_object.items);
        desktop_repository.open_claude_link(&launch_view.url).await
    }
}

/// Shows the clean-up pages of several cards, to clean them up together.
pub struct ShowBundledCleanUpPageAction {
    pub bundled_clean_up_page_object: BundledCleanUpPageObject,
    pub now: Timestamp,
}

impl ShowBundledCleanUpPageAction {
    /// # Errors
    ///
    /// Returns a 404 when no card is asked for or the board lacks one of them, and an error when the board
    /// cannot be built.
    pub async fn handle(self, board_sources: BoardSourcesObject<'_>) -> laravel::Result<Vec<CleanUpPageView>> {
        if self.bundled_clean_up_page_object.keys.is_empty() {
            return Err(laravel::abort(404));
        }
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        self.bundled_clean_up_page_object
            .keys
            .iter()
            .map(|key| Ok(find_card(&board_entity.cards, key)?.clean_up_page_view()))
            .collect()
    }
}

/// Starts one new Claude Desktop session that removes what was chosen of several cards' work, with its
/// prompt unsent.
pub struct StartBundledCleanUpAction {
    pub bundled_clean_up_object: BundledCleanUpObject,
    pub now: Timestamp,
}

impl StartBundledCleanUpAction {
    /// # Errors
    ///
    /// Returns a 404 when the board lacks one of the cards, and an error when the board cannot be built or
    /// the link cannot be handed to Windows.
    pub async fn handle(
        self,
        board_sources: BoardSourcesObject<'_>,
        desktop_repository: &dyn DesktopRepository,
    ) -> laravel::Result<()> {
        let board_entity = ShowBoardAction { now: self.now }.handle(board_sources).await?;
        let chosen = self
            .bundled_clean_up_object
            .clean_up_objects
            .iter()
            .map(|clean_up_object| {
                Ok((
                    find_card(&board_entity.cards, &clean_up_object.key)?,
                    clean_up_object.items.as_slice(),
                ))
            })
            .collect::<laravel::Result<Vec<_>>>()?;
        desktop_repository
            .open_claude_link(&bundled_clean_up_launch_view(&chosen).url)
            .await
    }
}
