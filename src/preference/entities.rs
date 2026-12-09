use serde::{Deserialize, Serialize};

/// A key the board's cards can be sorted on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
pub enum BoardSortKeyEnum {
    #[serde(rename = "kleur")]
    Colour,
    #[serde(rename = "prioriteit")]
    Priority,
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "ticket")]
    Ticket,
}

/// How the user last left the board.
pub struct BoardPreferenceEntity {
    pub project: String,
    pub sort: Vec<BoardSortKeyEnum>,
    pub only_mine: bool,
    pub show_archived: bool,
    pub column: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardPreferenceView {
    pub project: String,
    pub sort: Vec<BoardSortKeyEnum>,
    pub only_mine: bool,
    pub show_archived: bool,
    pub column: String,
}

impl BoardPreferenceEntity {
    pub fn to_view(&self) -> BoardPreferenceView {
        BoardPreferenceView {
            project: self.project.clone(),
            sort: self.sort.clone(),
            only_mine: self.only_mine,
            show_archived: self.show_archived,
            column: self.column.clone(),
        }
    }
}
