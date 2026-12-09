use crate::preference::entities::BoardSortKeyEnum;

/// How the board is left, as the board page sends it after every change.
#[laravel::input]
#[validate(anyone)]
pub struct BoardPreferenceInput {
    /// The chosen project; absent or empty for every project.
    project: Option<String>,
    sort: Vec<BoardSortKeyEnum>,
    only_mine: bool,
    show_archived: bool,
    /// The column shown on a narrow screen; absent or empty for the first one.
    column: Option<String>,
}

/// How the board is left.
pub struct BoardPreferenceObject {
    pub project: String,
    pub sort: Vec<BoardSortKeyEnum>,
    pub only_mine: bool,
    pub show_archived: bool,
    pub column: String,
}

impl From<BoardPreferenceInput> for BoardPreferenceObject {
    fn from(input: BoardPreferenceInput) -> Self {
        Self {
            project: input.project.unwrap_or_default(),
            sort: input.sort,
            only_mine: input.only_mine,
            show_archived: input.show_archived,
            column: input.column.unwrap_or_default(),
        }
    }
}
