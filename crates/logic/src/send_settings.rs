//! Send my settings (C14, 0.25.6; the redesign's page 23, Plenty Core 0.35.2's `plenty_backup::send`): the app's
//! settings only, group by group, to a file, another of my phones or someone at home; contacts, calls and texts stay
//! here. The privacy group starts unticked. What comes in is taken only for the groups chosen, each setting through
//! the settings rules: a pack can't set a setting Talk doesn't have, a this-phone-only one, or turn a safety switch
//! off.

use std::collections::BTreeMap;

use plenty_backup::send::{self, Group, Received};
use plenty_backup::settings::{Rules, Setting};
use serde_json::{json, Value};
use talk::flavour::Flavour;
use talk::settings::{self as ts, Who};

use crate::kept::Kept;
use crate::w;

/// The privacy and safety settings: their own group, unticked to start, and only ever turned on by a pack.
const PRIVATE: [&str; 4] = [
    ts::SCAM_CHECK,
    ts::SCAM_BLOCK,
    ts::LINK_PREVIEWS,
    crate::pages::SECURE_SCREEN,
];
/// What's data rather than a setting, kept out of every group.
const NOT_SETTINGS: [&str; 2] = ["shares", "daily"];

/// The settings the app has (`talk::settings::all`, for this app), with what they're kept in.
fn known(f: Flavour) -> Vec<ts::Setting> {
    ts::all()
        .into_iter()
        .filter(|s| match s.who {
            Who::All => true,
            Who::Calls => f.calls(),
            Who::Texts => f.texting(),
        })
        .filter(|s| s.file == ts::MAIN || s.file == ts::MESSAGE_EXTRAS)
        .filter(|s| !NOT_SETTINGS.contains(&s.key))
        .collect()
}

/// The groups: Calls and the dial pad, Texts, Contacts and the app, and Privacy and safety (unticked to start).
pub fn groups(f: Flavour) -> Vec<Group> {
    let all = known(f);
    let of = |who: Who| -> Vec<&'static str> {
        all.iter()
            .filter(|s| s.who == who && !PRIVATE.contains(&s.key))
            .map(|s| s.key)
            .collect()
    };
    let mut out = Vec::new();
    let calls = of(Who::Calls);
    if !calls.is_empty() {
        out.push(Group::new(
            "calls",
            &w("talk_send_group_calls"),
            &w("talk_send_group_calls_line"),
            &calls,
        ));
    }
    let texts = of(Who::Texts);
    if !texts.is_empty() {
        out.push(Group::new(
            "texts",
            &w("talk_send_group_texts"),
            &w("talk_send_group_texts_line"),
            &texts,
        ));
    }
    out.push(Group::new(
        "app",
        &w("talk_send_group_app"),
        &w("talk_send_group_app_line"),
        &of(Who::All),
    ));
    out.push(
        Group::new(
            "privacy",
            &w("talk_send_group_privacy"),
            &w("talk_send_group_privacy_line"),
            &PRIVATE,
        )
        .private(),
    );
    out
}

/// A kept value as a typed setting.
fn typed(v: &Value) -> Option<Setting> {
    Some(match v {
        Value::Bool(b) => Setting::Bool(*b),
        Value::Number(n) => match n.as_i64() {
            Some(i) => match i32::try_from(i) {
                Ok(small) => Setting::Int(small),
                Err(_) => Setting::Long(i),
            },
            None => Setting::Float(n.as_f64().unwrap_or(0.0) as f32),
        },
        Value::String(t) => Setting::Text(t.clone()),
        Value::Array(a) => Setting::Texts(
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect(),
        ),
        _ => return None,
    })
}

/// A typed setting as it's kept.
fn kept_value(s: &Setting) -> Value {
    match s {
        Setting::Bool(b) => json!(b),
        Setting::Int(i) => json!(i),
        Setting::Long(i) => json!(i),
        Setting::Float(x) => json!(x),
        Setting::Text(t) => json!(t),
        Setting::Texts(t) => json!(t),
    }
}

/// The app's settings now, by key (as set, or their defaults).
pub fn current(f: Flavour, k: &Kept) -> BTreeMap<String, Setting> {
    known(f)
        .iter()
        .filter_map(|s| {
            let v = k.get(s.file, s.key)?;
            Some((s.key.to_string(), typed(&v)?))
        })
        .collect()
}

/// The pack of the `chosen` groups.
pub fn pack(f: Flavour, k: &Kept, chosen: &[String]) -> Value {
    let files: BTreeMap<&str, &str> = known(f).iter().map(|s| (s.key, s.file)).collect();
    let stays = move |key: &str| files.get(key).is_some_and(|file| ts::stays_here(file, key));
    send::pack(
        &f.package(false),
        &current(f, k),
        &groups(f),
        chosen,
        &stays,
    )
}

/// What came, for this app (`None`: not Talk's settings, or a newer kind of pack).
pub fn unpack(f: Flavour, bytes: &[u8]) -> Option<Received> {
    let v: Value = serde_json::from_slice(bytes).ok()?;
    send::unpack(&v, &f.package(false)).ok()
}

/// The rules every setting that comes in meets.
fn rules(f: Flavour) -> Rules {
    let mut r = Rules::default();
    for s in known(f) {
        if let Some(t) = typed(&s.default) {
            r.defaults.insert(s.key.to_string(), t);
        }
    }
    r.app_text.insert(
        "talk_start_tab".into(),
        Box::new(|t: &str| ts::text_ok("talk_start_tab", t)),
    );
    // the safety switches only ever go on (and link previews only to Tap to load)
    for key in [ts::SCAM_CHECK, ts::SCAM_BLOCK, crate::pages::SECURE_SCREEN] {
        r.guarded.insert(key.to_string(), Some(Setting::Bool(true)));
    }
    r.guarded.insert(
        ts::LINK_PREVIEWS.to_string(),
        Some(Setting::Text(ts::LINKS_TAP.into())),
    );
    r
}

/// Writes the `chosen` groups' settings that pass the rules: how many changed.
pub fn take(f: Flavour, k: &mut Kept, received: &Received, chosen: &[String]) -> usize {
    let files: BTreeMap<&str, &str> = known(f).iter().map(|s| (s.key, s.file)).collect();
    let taken = send::take(received, chosen, &groups(f), &current(f, k), &rules(f));
    let mut n = 0;
    for (key, s) in taken {
        if let Some(file) = files.get(key.as_str()) {
            if k.set(file, &key, kept_value(&s)) {
                n += 1;
            }
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_go_group_by_group_and_come_back_through_the_rules() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let gs = groups(Flavour::Talk);
        assert_eq!(gs.len(), 4);
        assert_eq!(
            send::ticked_to_start(&gs),
            ["calls", "texts", "app"].map(String::from)
        );
        assert!(gs.iter().all(|g| !g.keys.is_empty()));
        assert!(k.set(ts::MAIN, "dialpad_beeps", json!(false)));
        assert!(k.set(ts::MAIN, ts::SCAM_CHECK, json!(false)));
        let all: Vec<String> = gs.iter().map(|g| g.id.clone()).collect();
        let p = pack(Flavour::Talk, &k, &all);
        let bytes = serde_json::to_vec(&p).unwrap();
        // another phone: the beeps go off, but the scam check can't be turned off by a pack
        let other = tempfile::tempdir().unwrap();
        let mut k2 = Kept::load(other.path());
        let got = unpack(Flavour::Talk, &bytes).unwrap();
        assert!(take(Flavour::Talk, &mut k2, &got, &all) >= 1);
        assert!(!k2.on("dialpad_beeps"));
        assert!(k2.on(ts::SCAM_CHECK));
        // not Talk's
        assert!(unpack(Flavour::Talk, b"{}").is_none());
        // Messages has no calls group
        assert!(!groups(Flavour::Messages).iter().any(|g| g.id == "calls"));
    }
}
