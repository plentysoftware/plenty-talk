//! What 0.20.4 kept about a person beyond their contact card: emergency contacts (the contact group "Emergency
//! contacts", `EmergencyGroup.kt`), each number's SIM for calls (Fossify Phone's `remember_sim_<number>`, this phone's
//! own), and Birthdays in Plenty Calendar (`ContactsExtras.Birthdays`: Calendar reads them from the contacts itself).

use serde_json::{json, Value};
use talk::records::Contact;
use talk::settings::{
    MAIN, MESSAGE_PREVIEW, NAME_FIRST, NAME_FULL, NAME_LAST, NAME_MIDDLE, NAME_SHOWN,
    NICKNAME_FIRST, PREVIEW_FIRST, PREVIEW_NONE, PREVIEW_WHOLE,
};

use crate::kept::Kept;

/// The emergency contacts' group, as 0.20.4 named it (matched without minding case or spaces).
pub const EMERGENCY: &str = "Emergency contacts";

/// Plenty Calendar's packages (the released one first).
pub const CALENDARS: [&str; 2] = [
    "org.plentysoftware.calendar",
    "org.plentysoftware.calendar.debug",
];

/// Where to get Plenty Calendar when it isn't on the phone.
pub const APPS_SITE: &str = "https://apps.plentysoftware.org";

fn is_emergency_group(name: &str) -> bool {
    name.trim().eq_ignore_ascii_case(EMERGENCY)
}

/// Whether a contact is an emergency contact (in the group, in any of its accounts).
pub fn is_emergency(c: &Contact) -> bool {
    c.groups.iter().any(|g| is_emergency_group(g))
}

/// Puts a contact in the group, or takes it out (every spelling of it).
pub fn set_emergency(c: &mut Contact, on: bool) {
    c.groups.retain(|g| !is_emergency_group(g));
    if on {
        c.groups.push(EMERGENCY.into());
    }
}

/// The name Android already gives the group on this phone (0.20.4 matched any case), else [`EMERGENCY`].
pub fn emergency_name<'a>(names: impl Iterator<Item = &'a String>) -> String {
    names
        .into_iter()
        .find(|n| is_emergency_group(n))
        .cloned()
        .unwrap_or_else(|| EMERGENCY.into())
}

const SIM_PREFIX: &str = "remember_sim_";

/// A number as 0.20.4 keyed its SIM (Fossify's `normalizeCustomSIMNumber`: E.164 where it can, with the phone's
/// country calling code `cc` for a local number).
pub fn sim_key(number: &str, cc: &str) -> String {
    let d = talk::numbers::dialable(number);
    let digits: String = d.chars().filter(char::is_ascii_digit).collect();
    let e164 = if d.starts_with('+') {
        format!("+{digits}")
    } else if let Some(rest) = digits.strip_prefix('0') {
        format!("+{cc}{rest}")
    } else {
        digits
    };
    format!("{SIM_PREFIX}{e164}")
}

/// The SIM (its phone account id) chosen for calls to a number, if one was: 0.20.4's entry for the same number,
/// whichever way it was written (Fossify's own fallback compares the numbers).
pub fn sim_for(k: &Kept, number: &str) -> Option<String> {
    let f = k.files.get(MAIN)?;
    f.iter()
        .filter_map(|(key, v)| Some((key.strip_prefix(SIM_PREFIX)?, v)))
        .find(|(n, _)| talk::numbers::same(n, number))
        .and_then(|(_, v)| {
            // Gson's PhoneAccountHandleModel {"packageName", "className", "id"}, kept as text
            let parsed: Value = match v {
                Value::String(s) => serde_json::from_str(s).ok()?,
                other => other.clone(),
            };
            parsed
                .get("id")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        })
}

/// Chooses a SIM for calls to a number (`None`: the phone's own choice again).
pub fn set_sim(k: &mut Kept, number: &str, cc: &str, sim: Option<&str>) {
    let f = k.files.entry(MAIN.into()).or_default();
    let old: Vec<String> = f
        .keys()
        .filter(|key| {
            key.strip_prefix(SIM_PREFIX)
                .is_some_and(|n| talk::numbers::same(n, number))
        })
        .cloned()
        .collect();
    for key in old {
        f.remove(&key);
    }
    if let Some(id) = sim {
        // as Fossify Phone wrote it (the phone's own telephony service)
        let model = json!({
            "packageName": "com.android.phone",
            "className": "com.android.services.telephony.TelephonyConnectionService",
            "id": id,
        });
        f.insert(sim_key(number, cc), Value::String(model.to_string()));
    }
}

/// The SIM a tap moves on to: the phone's choice, then each SIM in turn, then the phone's choice again.
pub fn next_sim(now: Option<&str>, sims: &[String]) -> Option<String> {
    match now.and_then(|n| sims.iter().position(|s| s == n)) {
        None => sims.first().cloned(),
        Some(i) => sims.get(i + 1).cloned(),
    }
}

/// How lists show a person's name (DA-02): their nickname when "Use nickname first" is on and they have one, else
/// the part of the name chosen (the first name by default; middle, surname or the whole name). A name part that's
/// empty falls back to the whole name as Android shows it, so no one is ever shown blank.
pub fn short_name(c: &Contact, nickname_first: bool, shown: &str, surname_first: bool) -> String {
    if nickname_first && !c.nickname.trim().is_empty() {
        return c.nickname.trim().to_string();
    }
    let part = match shown {
        NAME_FULL => "",
        NAME_MIDDLE => c.middle.trim(),
        NAME_LAST => c.family.trim(),
        _ => c.given.trim(),
    };
    if part.is_empty() {
        c.display(surname_first)
    } else {
        part.to_string()
    }
}

/// The name settings as kept: (nickname first, which part).
pub fn name_choice(k: &Kept) -> (bool, String) {
    let nick = k.on(NICKNAME_FIRST);
    let shown = k
        .get(MAIN, NAME_SHOWN)
        .and_then(|v| v.as_str().map(str::to_string))
        .filter(|v| [NAME_FIRST, NAME_MIDDLE, NAME_LAST, NAME_FULL].contains(&v.as_str()))
        .unwrap_or_else(|| NAME_FIRST.to_string());
    (nick, shown)
}

/// What the messages list shows of a conversation's last text (TD-02): nothing, its first line (the default since
/// 0.24.8), or all of it.
pub fn preview(k: &Kept, snippet: &str) -> String {
    let how = k
        .get(MAIN, MESSAGE_PREVIEW)
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_else(|| PREVIEW_FIRST.to_string());
    match how.as_str() {
        PREVIEW_NONE => String::new(),
        PREVIEW_WHOLE => snippet.trim().to_string(),
        _ => snippet
            .trim()
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept() -> Kept {
        Kept::load(&std::env::temp_dir().join(format!(
            "talk-people-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )))
    }

    #[test]
    fn names_in_lists_and_the_preview() {
        let c = Contact {
            given: "Rebecca".into(),
            middle: "Jane".into(),
            family: "Testperson".into(),
            nickname: "Bec".into(),
            ..Contact::default()
        };
        let mut k = kept();
        // DA-02: the nickname, then the first name, by default
        let (nick, shown) = name_choice(&k);
        assert!(nick);
        assert_eq!(shown, "first");
        assert_eq!(short_name(&c, nick, &shown, false), "Bec");
        assert_eq!(short_name(&c, false, "first", false), "Rebecca");
        assert_eq!(short_name(&c, false, "middle", false), "Jane");
        assert_eq!(short_name(&c, false, "last", false), "Testperson");
        assert_eq!(
            short_name(&c, false, "full", false),
            "Rebecca Jane Testperson"
        );
        // a part that isn't there: the whole name, never blank
        let plain = Contact {
            given: "Lee".into(),
            ..Contact::default()
        };
        assert_eq!(short_name(&plain, true, "last", false), "Lee");
        k.set(MAIN, NAME_SHOWN, json!("odd"));
        assert_eq!(name_choice(&k).1, "first");
        // TD-02: the first line by default (0.24.8); none; the first line; the whole text
        let text = "Running late\nbe there soon";
        assert_eq!(preview(&k, text), "Running late");
        k.set(MAIN, MESSAGE_PREVIEW, json!("none"));
        assert_eq!(preview(&k, text), "");
        k.set(MAIN, MESSAGE_PREVIEW, json!("first"));
        assert_eq!(preview(&k, text), "Running late");
        k.set(MAIN, MESSAGE_PREVIEW, json!("whole"));
        assert_eq!(preview(&k, text), text);
    }

    #[test]
    fn emergency_contacts_are_a_group() {
        let mut c = Contact {
            groups: vec!["Family".into(), "emergency CONTACTS ".into()],
            ..Contact::default()
        };
        assert!(is_emergency(&c));
        set_emergency(&mut c, false);
        assert_eq!(c.groups, vec!["Family".to_string()]);
        set_emergency(&mut c, true);
        assert!(is_emergency(&c));
        let names = ["Work".to_string(), "Emergency Contacts".to_string()];
        assert_eq!(emergency_name(names.iter()), "Emergency Contacts");
        assert_eq!(emergency_name(names[..1].iter()), EMERGENCY);
    }

    #[test]
    fn each_numbers_sim_as_0_20_4_kept_it() {
        let mut k = kept();
        // 0.20.4's entry, by E.164
        k.files.entry(MAIN.into()).or_default().insert(
            "remember_sim_+61400111222".into(),
            json!("{\"packageName\":\"com.android.phone\",\"className\":\"x\",\"id\":\"2\"}"),
        );
        assert_eq!(sim_for(&k, "0400 111 222").as_deref(), Some("2"));
        assert_eq!(sim_for(&k, "0400 999 888"), None);
        set_sim(&mut k, "0400 111 222", "61", Some("1"));
        assert_eq!(sim_for(&k, "+61 400 111 222").as_deref(), Some("1"));
        assert!(k.files[MAIN].contains_key("remember_sim_+61400111222"));
        set_sim(&mut k, "0400111222", "61", None);
        assert_eq!(sim_for(&k, "0400 111 222"), None);
        assert!(talk::settings::stays_here(
            MAIN,
            &sim_key("0400111222", "61")
        ));
    }

    #[test]
    fn a_tap_moves_to_the_next_sim() {
        let sims = vec!["1".to_string(), "2".to_string()];
        assert_eq!(next_sim(None, &sims).as_deref(), Some("1"));
        assert_eq!(next_sim(Some("1"), &sims).as_deref(), Some("2"));
        assert_eq!(next_sim(Some("2"), &sims), None);
        assert_eq!(next_sim(Some("gone"), &sims).as_deref(), Some("1"));
    }
}
