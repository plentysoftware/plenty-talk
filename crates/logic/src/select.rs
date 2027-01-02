//! Choosing several rows at once in the Calls, Messages and Contacts lists (0.24.6, Declan 24 Dec; Fossify's way):
//! a hold starts choosing with that row, a tap adds or takes away a row, Back or the last row taken away ends it.
//! The top bar shows how many, Select all, Select none and the actions that suit every row chosen, the same as one
//! row's own menu. What's chosen is Plenty Core's `plenty_ui::select::Selection` (by each row's own key, so a list
//! read again or searched keeps it); this is which actions each list offers.

/// Which list the rows are chosen in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List {
    /// The call history.
    Calls,
    /// The conversations.
    Messages,
    /// The contacts.
    Contacts,
}

/// What's true of every row chosen, for which way round an action goes (Pin or Unpin, and so on).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Facts {
    /// Every row chosen is pinned.
    pub all_pinned: bool,
    /// Every conversation chosen has nothing unread.
    pub all_read: bool,
    /// Every conversation chosen is muted.
    pub all_muted: bool,
    /// The rows are in the archive (Unarchive in Archive's place).
    pub archived: bool,
    /// Every row chosen has a number that can be blocked.
    pub can_block: bool,
    /// Which way Move goes for the contacts chosen (0.25.8): to Plenty Connect, to this phone, or none.
    pub moves: Option<crate::storage::To>,
    /// Some contacts on this phone could go to Plenty Connect (Select all on this phone).
    pub some_on_phone: bool,
}

/// One action in the top bar: its words' key, its id, and whether it takes things away (shown in the danger colour,
/// asked first when more than one row is chosen).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    /// The words' key.
    pub words: &'static str,
    /// The id the app acts on.
    pub id: &'static str,
    /// Takes things away.
    pub danger: bool,
}

const fn act(words: &'static str, id: &'static str, danger: bool) -> Action {
    Action { words, id, danger }
}

/// The actions for the rows chosen: the ones of a single row's menu that make sense for many, nothing when none
/// are chosen.
pub fn actions(list: List, count: usize, f: Facts) -> Vec<Action> {
    if count == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let block = act("talk_block", "sel_block", false);
    match list {
        List::Calls => {
            if f.can_block {
                out.push(block);
            }
        }
        List::Messages => {
            out.push(if f.all_pinned {
                act("talk_unpin", "sel_unpin", false)
            } else {
                act("talk_pin", "sel_pin", false)
            });
            out.push(if f.all_read {
                act("talk_mark_unread", "sel_unread", false)
            } else {
                act("talk_mark_read", "sel_read", false)
            });
            out.push(if f.all_muted {
                act("talk_unmute", "sel_unmute", false)
            } else {
                act("talk_mute", "sel_mute", false)
            });
            out.push(if f.archived {
                act("talk_unarchive", "sel_unarchive", false)
            } else {
                act("talk_archive", "sel_archive", false)
            });
            if f.can_block {
                out.push(block);
            }
        }
        List::Contacts => {
            out.push(if f.all_pinned {
                act("talk_unpin", "sel_unpin", false)
            } else {
                act("talk_pin", "sel_pin", false)
            });
            out.push(act("talk_share", "sel_share", false));
            match f.moves {
                Some(crate::storage::To::Connect) => {
                    out.push(act("talk_move_to_connect", "sel_move_connect", false));
                }
                Some(crate::storage::To::Phone) => {
                    out.push(act("talk_move_to_phone", "sel_move_phone", false));
                }
                None => {}
            }
            if f.some_on_phone {
                out.push(act("talk_select_all_phone", "sel_all_phone", false));
            }
            if f.can_block {
                out.push(block);
            }
        }
    }
    out.push(act("talk_delete", "sel_delete", true));
    out
}

/// Whether an action on these rows is asked about first (taking away more than one thing; one goes to the bin with
/// Undo, as a single row's Delete).
pub fn asks_first(a: &Action, count: usize) -> bool {
    a.danger && count > 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_list_gets_its_own_actions_the_right_way_round() {
        let ids = |l, f| -> Vec<&str> { actions(l, 3, f).iter().map(|a| a.id).collect() };
        let f = Facts {
            can_block: true,
            ..Facts::default()
        };
        assert_eq!(ids(List::Calls, f), ["sel_block", "sel_delete"]);
        assert_eq!(
            ids(List::Messages, f),
            [
                "sel_pin",
                "sel_read",
                "sel_mute",
                "sel_archive",
                "sel_block",
                "sel_delete"
            ]
        );
        let g = Facts {
            all_pinned: true,
            all_read: true,
            all_muted: true,
            archived: true,
            can_block: false,
            moves: None,
            some_on_phone: false,
        };
        assert_eq!(
            ids(List::Messages, g),
            [
                "sel_unpin",
                "sel_unread",
                "sel_unmute",
                "sel_unarchive",
                "sel_delete"
            ]
        );
        assert_eq!(
            ids(List::Contacts, g),
            ["sel_unpin", "sel_share", "sel_delete"]
        );
        let delete = actions(List::Contacts, 2, g)
            .pop()
            .unwrap_or(act("", "", false));
        assert!(asks_first(&delete, 2));
        assert!(!asks_first(&delete, 1), "one goes to the bin with Undo");
        // Move goes the way that makes sense (0.25.8), with Select all on this phone beside it
        let m = Facts {
            moves: Some(crate::storage::To::Connect),
            some_on_phone: true,
            ..g
        };
        assert_eq!(
            ids(List::Contacts, m),
            [
                "sel_unpin",
                "sel_share",
                "sel_move_connect",
                "sel_all_phone",
                "sel_delete"
            ]
        );
        let back = Facts {
            moves: Some(crate::storage::To::Phone),
            ..g
        };
        assert!(ids(List::Contacts, back).contains(&"sel_move_phone"));
        // every action's words are the app's
        for l in [List::Calls, List::Messages, List::Contacts] {
            for a in actions(l, 1, f).into_iter().chain(actions(l, 1, g)) {
                assert!(crate::words::has(a.words), "{}", a.words);
            }
        }
    }
}
