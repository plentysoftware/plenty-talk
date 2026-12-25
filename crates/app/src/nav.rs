//! Back always goes back (0.24.7, Declan on the Pixel 9a: a conversation, its details, the conversation again, and
//! so on forever; Back never reached Messages or left the app). The pages a conversation, a contact's page or a list
//! was opened from are kept on Plenty Core's page stack (`plenty_ui::pages::Stack`, the Back rule of Plenty Core
//! 0.34.7), the page in front on top. Back takes it off and opens the one under it as it was, never adding to the
//! stack, and opening a page that's already on it goes back to it, closing everything above it. A page opened from
//! the tabs, Settings or any page off the stack starts a new one.

use plenty_ui::pages::Stack;
use talk_logic::rows::Conversation;

/// A page on the stack.
#[derive(Debug, Clone)]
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

/// Two steps are the same page by [`Step::same`] (the page stack finds a page already open by it).
impl PartialEq for Step {
    fn eq(&self, other: &Step) -> bool {
        self.same(other)
    }
}

/// The stack as `to` opens from `from` (None: the tabs, Settings or another page off the stack). True when it starts
/// a new stack, so the page remembers where it was opened from.
pub(crate) fn arrive(stack: &mut Stack<Step>, from: Option<Step>, to: &Step) -> bool {
    let Some(from) = from else {
        *stack = Stack::default();
        stack.open(to.clone());
        return true;
    };
    // shown again in place (a search, a pin): nothing changes
    if from == *to {
        return false;
    }
    // the page it's opened from is on top (unless it was opened off the stack)
    if stack.top() != Some(&from) {
        stack.open(from);
    }
    // already on the stack: back to it, everything above it closing; else on top
    stack.open(to.clone());
    false
}

/// Back from the page on top: the page under it, to open again as it was; None when it was the first page (Back
/// goes where the first page was opened from). Never opens a page that isn't already there.
pub(crate) fn back(stack: &mut Stack<Step>) -> Option<Step> {
    stack.back()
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
        let mut s = Stack::default();
        assert!(arrive(&mut s, None, &conv(7)));
        assert!(!arrive(&mut s, Some(conv(7)), &list("details")));
        assert_eq!(s.pages(), [conv(7), list("details")]);
        assert!(!arrive(&mut s, Some(list("details")), &conv(7)));
        assert_eq!(s.pages(), [conv(7)]);
        assert_eq!(back(&mut s), None, "Back goes to Messages");

        // a contact's page from Contacts, Text, then the card again from the conversation
        assert!(arrive(&mut s, None, &Step::Person(3)));
        arrive(&mut s, Some(Step::Person(3)), &conv(9));
        assert_eq!(s.pages(), [Step::Person(3), conv(9)]);
        arrive(&mut s, Some(conv(9)), &Step::Person(3));
        assert_eq!(s.pages(), [Step::Person(3)]);
        assert_eq!(back(&mut s), None, "Back goes to Contacts");

        // a call's page, its contact, their conversation: Back goes back through each once
        arrive(&mut s, None, &list("call"));
        arrive(&mut s, Some(list("call")), &Step::Person(3));
        arrive(&mut s, Some(Step::Person(3)), &conv(9));
        assert_eq!(s.depth(), 3);
        // shown again in place: nothing changes
        assert!(!arrive(&mut s, Some(conv(9)), &conv(9)));
        assert_eq!(s.depth(), 3);
        assert_eq!(back(&mut s), Some(Step::Person(3)));
        assert_eq!(back(&mut s), Some(list("call")));
        assert_eq!(back(&mut s), None);
        // a page from the tabs starts again
        assert!(arrive(&mut s, None, &conv(1)));
        assert_eq!(s.depth(), 1);
    }

    #[test]
    fn a_page_opened_off_the_stack_goes_under_the_next() {
        // the details opened from a conversation the stack didn't have on top
        let mut s = Stack::default();
        arrive(&mut s, None, &list("call"));
        arrive(&mut s, Some(conv(4)), &list("details"));
        assert_eq!(s.pages(), [list("call"), conv(4), list("details")]);
        assert_eq!(back(&mut s), Some(conv(4)));
    }

    #[test]
    fn a_conversation_without_a_thread_is_known_by_its_numbers() {
        assert!(by_number().same(&by_number()));
        assert!(!by_number().same(&conv(4)));
        assert!(conv(4).same(&conv(4)));
        assert!(!conv(4).same(&conv(5)));
        assert_eq!(conv(4), conv(4));
    }
}
