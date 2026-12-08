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
    pub url: String,
}

pub struct TicketEntityCollection(pub Vec<TicketEntity>);
