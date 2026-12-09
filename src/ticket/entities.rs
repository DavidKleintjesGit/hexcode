/// A Jira issue key such as `CSM-3654`, always in upper case.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TicketKey(pub String);

impl TicketKey {
    /// The first ticket key in a text such as a branch name: letters and digits, a dash and a number.
    pub fn find_in(text: &str) -> Option<Self> {
        let characters: Vec<char> = text.chars().collect();
        for start in 0..characters.len() {
            let starts_word = start == 0 || !characters[start - 1].is_ascii_alphanumeric();
            if !starts_word || !characters[start].is_ascii_alphabetic() {
                continue;
            }
            let mut dash = start + 1;
            while dash < characters.len() && characters[dash].is_ascii_alphanumeric() {
                dash += 1;
            }
            if characters.get(dash) != Some(&'-') || !(2..=10).contains(&(dash - start)) {
                continue;
            }
            let mut end = dash + 1;
            while end < characters.len() && characters[end].is_ascii_digit() {
                end += 1;
            }
            if end > dash + 1 {
                let key: String = characters[start..end].iter().collect();
                return Some(Self(key.to_ascii_uppercase()));
            }
        }
        None
    }
}

/// A Jira ticket assigned to the user that is not done yet.
pub struct TicketEntity {
    pub key: TicketKey,
    pub summary: String,
    pub status: String,
    /// Whether Jira counts the ticket's status as in progress.
    pub in_progress: bool,
    pub description: String,
    pub labels: Vec<String>,
    pub priority: Option<TicketPriorityEnum>,
    pub url: String,
}

/// How urgent Jira says a ticket is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TicketPriorityEnum {
    Highest,
    High,
    Medium,
    Low,
    Lowest,
}

impl TicketPriorityEnum {
    /// The priority's height, from 5 for `Highest` down to 1 for `Lowest`.
    pub fn level(self) -> u8 {
        match self {
            Self::Highest => 5,
            Self::High => 4,
            Self::Medium => 3,
            Self::Low => 2,
            Self::Lowest => 1,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Highest => "Prioriteit: hoogste",
            Self::High => "Prioriteit: hoog",
            Self::Medium => "Prioriteit: gemiddeld",
            Self::Low => "Prioriteit: laag",
            Self::Lowest => "Prioriteit: laagste",
        }
    }
}

pub struct TicketEntityCollection(pub Vec<TicketEntity>);
