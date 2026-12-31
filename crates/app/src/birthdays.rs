//! Birthdays that help (X12, 0.25.6): the week-before and on-the-day reminders, planned again whenever the contacts
//! or the settings change (only when what's planned would change).

use crate::{AppPhone, Ui};

/// What was planned last, so it's set only on a change.
static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Plans the reminders from the contacts as read (nothing while they aren't read yet).
pub(crate) fn replan(phone: &dyn AppPhone, u: &Ui) {
    if u.contacts.is_empty() {
        return;
    }
    let plan = talk_logic::birthdays::plan(&u.k, &u.contacts, phone.now(), |x| phone.offset(x));
    let key: String = plan
        .iter()
        .map(|p| format!("{}={}|{}|{};", p.id, p.at, p.title, p.line))
        .collect();
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if *last != key {
        phone.plan_birthdays(&plan);
        *last = key;
    }
}
