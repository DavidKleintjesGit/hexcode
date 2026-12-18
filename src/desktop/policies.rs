/// Whether a row on the clean-up page can be chosen, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanUpChoiceEnum {
    /// The row belongs to a ticket Jira counts as done.
    Done,
    /// The row belongs to a ticket Jira does not count as done, or does not know.
    Open,
    /// The row belongs to a ticket, and Jira was not asked or did not answer.
    Unchecked,
    /// The row belongs to no ticket; it was made for another reason.
    WithoutTicket,
}

impl CleanUpChoiceEnum {
    pub fn selectable(self) -> bool {
        self == Self::Done
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Done => "Klaar in Jira",
            Self::Open => "Ticket nog open",
            Self::Unchecked => "Jira niet nagekeken",
            Self::WithoutTicket => "Ter info",
        }
    }

    pub fn tone(self) -> &'static str {
        match self {
            Self::Done => "green",
            Self::Open => "gold",
            Self::Unchecked | Self::WithoutTicket => "quiet",
        }
    }
}

/// What is known about one row on the clean-up page.
pub struct CleanUpChoiceFactsObject {
    pub has_ticket: bool,
    /// Whether Jira counts the ticket as done; `None` when Jira was not asked or did not answer.
    pub done_in_jira: Option<bool>,
}

/// Only what belongs to a ticket that is done in Jira may be cleaned up.
pub struct CleanUpChoicePolicy;

impl CleanUpChoicePolicy {
    pub fn decide(&self, facts: CleanUpChoiceFactsObject) -> CleanUpChoiceEnum {
        match (facts.has_ticket, facts.done_in_jira) {
            (false, _) => CleanUpChoiceEnum::WithoutTicket,
            (true, None) => CleanUpChoiceEnum::Unchecked,
            (true, Some(true)) => CleanUpChoiceEnum::Done,
            (true, Some(false)) => CleanUpChoiceEnum::Open,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_up_choice_policy_allows_a_ticket_done_in_jira() {
        let facts = CleanUpChoiceFactsObject {
            has_ticket: true,
            done_in_jira: Some(true),
        };

        assert_eq!(CleanUpChoicePolicy.decide(facts), CleanUpChoiceEnum::Done);
    }

    #[test]
    fn clean_up_choice_policy_keeps_an_open_ticket() {
        let facts = CleanUpChoiceFactsObject {
            has_ticket: true,
            done_in_jira: Some(false),
        };

        assert_eq!(CleanUpChoicePolicy.decide(facts), CleanUpChoiceEnum::Open);
    }

    #[test]
    fn clean_up_choice_policy_keeps_a_ticket_jira_did_not_answer_for() {
        let facts = CleanUpChoiceFactsObject {
            has_ticket: true,
            done_in_jira: None,
        };

        assert_eq!(CleanUpChoicePolicy.decide(facts), CleanUpChoiceEnum::Unchecked);
    }

    #[test]
    fn clean_up_choice_policy_keeps_everything_without_a_ticket() {
        let facts = CleanUpChoiceFactsObject {
            has_ticket: false,
            done_in_jira: Some(true),
        };

        assert_eq!(CleanUpChoicePolicy.decide(facts), CleanUpChoiceEnum::WithoutTicket);
    }
}
