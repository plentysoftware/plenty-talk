//! Back always goes back (0.24.7, Declan on the Pixel 9a: a conversation, its details, the conversation again, and
//! so on forever; Back never reached Messages or left the app). The pages a conversation, a contact's page or a list
//! was opened from make a trail. Back takes the last one off and opens it as it was, never adding to the trail, and
//! opening a page that's already on the trail goes back to it, leaving everything after it. A page opened from the
//! tabs, Settings or any page off the trail starts a new one.

use talk_logic::rows::Conversation;

/// A page on the trail.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Step {
    /// A conversation.
    Conversation(Conversation),
    /// A contact's page, by its place in the contacts.
    Person(usize),
    /// A list page: its kind, and what it's about.
    List(String, String),
}

impl Step {
    /// The same page: a conversation by its thread (by its numbers before it has one).
    pub(crate) fn same(&self, other: &Step) -> bool {
        match (self, other) {
            (Step::Conversation(a), Step::Conversation(b)) => {
                if a.thread != 0 && b.thread != 0 {
                    a.thread == b.thread
                } else {
                    a.numbers == b.numbers
                }
            }
            (Step::Person(a), Step::Person(b)) => a == b,
            (Step::List(a, x), Step::List(b, y)) => a == b && x == y,
            _ => false,
        }
    }
}

/// The trail as `to` opens from `from` (None: the tabs, Settings or another page off the trail). True when it
/// starts a new trail, so the page remembers where it was opened from.
pub(crate) fn arrive(trail: &mut Vec<Step>, from: Option<Step>, to: &Step) -> bool {
    let Some(from) = from else {
        trail.clear();
        return true;
    };
    // shown again in place (a search, a pin): nothing changes
    if from.same(to) {
        return false;
    }
    // already on the trail: back to it
    if let Some(at) = trail.iter().position(|s| s.same(to)) {
        trail.truncate(at);
        return false;
    }
    trail.push(from);
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conv(thread: i64) -> Step {
        Step::Conversation(Conversation {
            thread,
            ..Conversation::default()
        })
    }

    fn list(kind: &str) -> Step {
        Step::List(kind.into(), String::new())
    }

    fn by_number() -> Step {
        Step::Conversation(Conversation {
            numbers: vec!["0400 000 001".into()],
            ..Conversation::default()
        })
    }

    #[test]
    fn back_always_goes_back_and_never_round_in_a_loop() {
        // a conversation from Messages, its details, then Message on the details
        let mut trail = Vec::new();
        assert!(arrive(&mut trail, None, &conv(7)));
        assert!(!arrive(&mut trail, Some(conv(7)), &list("details")));
        assert_eq!(trail, vec![conv(7)]);
        assert!(!arrive(&mut trail, Some(list("details")), &conv(7)));
        assert!(trail.is_empty(), "Back goes to Messages");

        // a contact's page from Contacts, Text, then the card again from the conversation
        assert!(arrive(&mut trail, None, &Step::Person(3)));
        arrive(&mut trail, Some(Step::Person(3)), &conv(9));
        assert_eq!(trail, vec![Step::Person(3)]);
        arrive(&mut trail, Some(conv(9)), &Step::Person(3));
        assert!(trail.is_empty(), "Back goes to Contacts");

        // a call's page, its contact, their conversation: Back goes back through each once
        arrive(&mut trail, None, &list("call"));
        arrive(&mut trail, Some(list("call")), &Step::Person(3));
        arrive(&mut trail, Some(Step::Person(3)), &conv(9));
        assert_eq!(trail, vec![list("call"), Step::Person(3)]);
        // shown again in place: nothing changes
        assert!(!arrive(&mut trail, Some(conv(9)), &conv(9)));
        assert_eq!(trail.len(), 2);
        // a page from the tabs starts again
        assert!(arrive(&mut trail, None, &conv(1)));
        assert!(trail.is_empty());
    }

    #[test]
    fn a_conversation_without_a_thread_is_known_by_its_numbers() {
        assert!(by_number().same(&by_number()));
        assert!(!by_number().same(&conv(4)));
        assert!(conv(4).same(&conv(4)));
        assert!(!conv(4).same(&conv(5)));
    }
}
