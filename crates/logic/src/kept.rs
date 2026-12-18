//! What the four apps keep beside Android's own stores (handover §9.1). Settings keep 0.20.4's files and keys
//! (`Prefs`, `plenty_message_extras`, `plenty_contact_groups`, `plenty_talk_backup`, `plenty_call_extras`'s entries,
//! `plenty_voicemail`), so a settings file, Move or phone sync from 0.20.4 keeps working. Each contact's colour is
//! kept in Plenty Core's store (collection `colour`, by the contact's lookup key), as are scam reports (`scam`).
//! The rest is one JSON file beside the store, `talk-app.json`, written whole and swapped in.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use plenty_store::Store;
use serde_json::{json, Map, Value};
use talk::groups::Groups;
use talk::notes::Notes;
use talk::scam;
use talk::settings::{self, MAIN};

/// The app's state file.
pub const STATE_FILE: &str = "talk-app.json";

/// The store's collections.
pub mod coll {
    /// Each contact's colour, by lookup key: `{"colour": "#RRGGBB"}`.
    pub const COLOUR: &str = "colour";
    /// The person's own "This is a scam" numbers (synced as `scam-reports`).
    pub const SCAM: &str = "scam-reports";
    /// Private contacts (moved from 0.20.4's `local_contacts.db`), by id.
    pub const PRIVATE: &str = "private_contact";
}

/// Everything kept, loaded once.
pub struct Kept {
    /// Where the state file is.
    pub dir: PathBuf,
    /// 0.20.4's settings files by name, key → value (as JSON).
    pub files: BTreeMap<String, Map<String, Value>>,
    /// Call notes.
    pub notes: Notes,
    /// Contact groups' sharing.
    pub groups: Groups,
    /// Not a scam (last nine digits), this phone's own.
    pub not_scam: Vec<String>,
    /// First open is done.
    pub opened: bool,
    /// The default-app step was offered.
    pub asked_default: bool,
    /// 0.20.4's things were taken over (or there were none).
    pub took_over: bool,
    /// Plenty Core's store (colours, scam reports, private contacts, the bin); `None` when it couldn't be opened.
    pub store: Option<Store>,
    /// The settings files as they were loaded (or last saved): a file this copy didn't change is taken from the disk
    /// when saving, so the phone's side (backups, sync) and the screens never undo each other's changes.
    loaded: BTreeMap<String, Map<String, Value>>,
}

/// A kept-state problem in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

impl Kept {
    /// Loads what's kept in `dir` (a fresh start when nothing is, or the file is damaged).
    pub fn load(dir: &Path) -> Kept {
        let text = fs::read_to_string(dir.join(STATE_FILE)).unwrap_or_default();
        let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        let files: BTreeMap<String, Map<String, Value>> = v
            .get("files")
            .and_then(Value::as_object)
            .map(|o| {
                o.iter()
                    .filter_map(|(k, x)| x.as_object().map(|m| (k.clone(), m.clone())))
                    .collect()
            })
            .unwrap_or_default();
        let note_entries: BTreeMap<String, String> = v
            .get("notes")
            .and_then(Value::as_object)
            .map(|o| {
                o.iter()
                    .filter_map(|(k, x)| x.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect()
            })
            .unwrap_or_default();
        let local: Vec<String> = v
            .get("groups_local")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let shares = files
            .get(settings::CONTACT_GROUPS)
            .and_then(|f| f.get("shares"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let flag = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
        Kept {
            dir: dir.to_path_buf(),
            loaded: files.clone(),
            files,
            notes: talk::notes::read(&note_entries),
            groups: Groups::read(shares.as_deref(), &local),
            not_scam: v
                .get("not_scam")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default(),
            opened: flag("opened"),
            asked_default: flag("asked_default"),
            took_over: flag("took_over"),
            store: Store::open(&dir.join("store")).ok(),
        }
    }

    /// Writes the state file (whole, then swapped in, so a cut-off write never leaves half a file).
    pub fn save(&mut self) -> Result<(), Problem> {
        let on_disk = Kept::load_files(&self.dir);
        for (name, there) in on_disk {
            if self.files.get(&name) == self.loaded.get(&name) {
                self.files.insert(name, there);
            }
        }
        if let Some(f) = self.files.get_mut(settings::CONTACT_GROUPS) {
            f.insert("shares".into(), json!(self.groups.shares_json()));
        } else {
            let mut m = Map::new();
            m.insert("shares".into(), json!(self.groups.shares_json()));
            self.files.insert(settings::CONTACT_GROUPS.into(), m);
        }
        let files: Map<String, Value> = self
            .files
            .iter()
            .map(|(k, m)| (k.clone(), Value::Object(m.clone())))
            .collect();
        let notes: Map<String, Value> = talk::notes::write(&self.notes)
            .into_iter()
            .map(|(k, v)| (k, Value::String(v)))
            .collect();
        let v = json!({
            "version": 1,
            "files": files,
            "notes": notes,
            "groups_local": self.groups.local,
            "not_scam": self.not_scam,
            "opened": self.opened,
            "asked_default": self.asked_default,
            "took_over": self.took_over,
        });
        let text =
            serde_json::to_string_pretty(&v).map_err(|_| Problem("couldn't write".into()))?;
        fs::create_dir_all(&self.dir).map_err(|_| storage())?;
        let tmp = self.dir.join(format!("{STATE_FILE}.new"));
        fs::write(&tmp, text).map_err(|_| storage())?;
        fs::rename(&tmp, self.dir.join(STATE_FILE)).map_err(|_| storage())?;
        self.loaded = self.files.clone();
        Ok(())
    }

    /// Reads one file again from the disk: the phone's side (a scheduled text sent in the background) may have
    /// changed it since this copy was loaded.
    pub fn reread(&mut self, name: &str) {
        let on_disk = Kept::load_files(&self.dir);
        match on_disk.get(name) {
            Some(m) => {
                self.files.insert(name.to_string(), m.clone());
                self.loaded.insert(name.to_string(), m.clone());
            }
            None => {
                self.files.remove(name);
                self.loaded.remove(name);
            }
        }
    }

    /// The settings files in the state file on the disk now.
    fn load_files(dir: &Path) -> BTreeMap<String, Map<String, Value>> {
        let text = fs::read_to_string(dir.join(STATE_FILE)).unwrap_or_default();
        let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        v.get("files")
            .and_then(Value::as_object)
            .map(|o| {
                o.iter()
                    .filter_map(|(k, x)| x.as_object().map(|m| (k.clone(), m.clone())))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// A setting's value: what's kept, else 0.20.4's default.
    pub fn get(&self, file: &str, key: &str) -> Option<Value> {
        self.files
            .get(file)
            .and_then(|f| f.get(key))
            .cloned()
            .or_else(|| settings::default_of(file, key))
    }

    /// The quick replies as kept, or 0.20.4's five while the person never changed the list (the setting's own
    /// default, "[]", isn't a list the person made).
    pub fn quick_replies(&self) -> Vec<String> {
        let kept = self
            .files
            .get(settings::MESSAGE_EXTRAS)
            .and_then(|f| f.get("quick_replies"))
            .map(|v| match v {
                Value::String(s) => s.clone(),
                v => v.to_string(),
            });
        talk::extras::replies(kept.as_deref())
    }

    /// A switch in `Prefs`.
    pub fn on(&self, key: &str) -> bool {
        self.on_in(MAIN, key)
    }

    /// A switch in a file.
    pub fn on_in(&self, file: &str, key: &str) -> bool {
        self.get(file, key)
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    /// A text in `Prefs` ("" when not set).
    pub fn text(&self, key: &str) -> String {
        self.get(MAIN, key)
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default()
    }

    /// Sets a setting (a text with a rule of its own must pass it, as 0.20.4's settings rules).
    pub fn set(&mut self, file: &str, key: &str, value: Value) -> bool {
        if let Some(t) = value.as_str() {
            if !settings::text_ok(key, t) {
                return false;
            }
        }
        self.files
            .entry(file.to_string())
            .or_default()
            .insert(key.to_string(), value);
        true
    }

    /// Each contact's colour by lookup key, from the store.
    pub fn colours(&self) -> BTreeMap<String, String> {
        let Some(st) = &self.store else {
            return BTreeMap::new();
        };
        st.list(coll::COLOUR)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|r| {
                r.data
                    .get("colour")
                    .and_then(Value::as_str)
                    .and_then(talk::colour::parse_hex)
                    .map(|c| (r.id, talk::colour::hex(c)))
            })
            .collect()
    }

    /// Sets (or with `None` takes away: automatic) a contact's colour.
    pub fn set_colour(&self, lookup: &str, colour: Option<&str>, now: i64) -> bool {
        let Some(st) = &self.store else {
            return false;
        };
        match colour.and_then(talk::colour::parse_hex) {
            Some(c) => st
                .put(
                    coll::COLOUR,
                    lookup,
                    json!({ "colour": talk::colour::hex(c) }),
                    now,
                )
                .is_ok(),
            None => st.forget(coll::COLOUR, lookup).is_ok(),
        }
    }

    /// What the person said about numbers: their reports (from the store) and Not a scam.
    pub fn scam_own(&self) -> scam::Own {
        let mut reported: Vec<String> = self
            .scam_reports()
            .into_iter()
            .map(|(_, digits)| digits)
            .collect();
        reported.sort();
        reported.dedup();
        scam::Own {
            reported,
            not_scam: self.not_scam.clone(),
        }
    }

    /// The person's own reports in the store: each record's id and its number's last nine digits (from `number`, or
    /// the id's last part for a record without one).
    fn scam_reports(&self) -> Vec<(String, String)> {
        self.store
            .as_ref()
            .and_then(|st| st.list(coll::SCAM).ok())
            .unwrap_or_default()
            .into_iter()
            .filter(|r| !r.deleted)
            .filter_map(|r| {
                let d = scam_digits(&r.id, &r.data);
                (!d.is_empty()).then_some((r.id, d))
            })
            .collect()
    }

    /// "This is a scam": kept and synced, under the person's id once on Plenty Connect (`<person>.scam.<digits>`,
    /// as Plenty Connect's `scam-reports` keeps them: one record per number for the person, on all their phones).
    pub fn report_scam(&self, number: &str, now: i64) -> bool {
        let d = talk::numbers::digits(number);
        match &self.store {
            Some(st) if !d.is_empty() => {
                if self.scam_reports().iter().any(|(_, x)| *x == d) {
                    return true;
                }
                st.put(
                    coll::SCAM,
                    &scam_id(&crate::sync::person(self), &d),
                    scam::report_record(number, now),
                    now,
                )
                .is_ok()
            }
            _ => false,
        }
    }

    /// "Not a scam" (this phone's own); also takes away the person's own report, on their other phones too (a
    /// report the server already has is deleted there; one it never had is just dropped).
    pub fn mark_not_scam(&mut self, number: &str, now: i64) {
        let d = talk::numbers::digits(number);
        if d.is_empty() {
            return;
        }
        if !self.not_scam.contains(&d) {
            self.not_scam.push(d.clone());
        }
        if let Some(st) = &self.store {
            for r in st.list(coll::SCAM).unwrap_or_default() {
                if r.deleted || scam_digits(&r.id, &r.data) != d {
                    continue;
                }
                let _ = if r.rev > 0 {
                    st.delete(coll::SCAM, &r.id, now)
                } else {
                    st.forget(coll::SCAM, &r.id)
                };
            }
        }
    }
}

/// A scam report's id: `<person>.scam.<last nine digits>` once the person is known on Plenty Connect, the digits
/// alone before (moved by [`crate::sync::rekey_scam`] when the phone joins).
pub fn scam_id(person: &str, digits: &str) -> String {
    if person.is_empty() {
        digits.to_string()
    } else {
        format!("{person}.scam.{digits}")
    }
}

/// A scam report's number (its last nine digits): the record's `number`, or its id's last part.
pub fn scam_digits(id: &str, data: &Value) -> String {
    match data.get("number").and_then(Value::as_str) {
        Some(n) => talk::numbers::digits(n),
        None => talk::numbers::digits(id.rsplit('.').next().unwrap_or(id)),
    }
}

fn storage() -> Problem {
    Problem("The phone's storage couldn't be written. Is it full?".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_and_loaded_again() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert!(k.on("group_subsequent_calls"));
        assert!(!k.on("hide_dialpad_numbers"));
        assert!(k.set(MAIN, "hide_dialpad_numbers", json!(true)));
        assert!(!k.set(MAIN, "talk_start_tab", json!("HOME")));
        assert!(k.set(MAIN, "talk_start_tab", json!("CONTACTS")));
        talk::notes::set(&mut k.notes, "12", 1000, Some("Ring back"), 5);
        k.groups
            .set("Family", "household", talk::groups::Place::Family);
        k.opened = true;
        k.mark_not_scam("+61 400 999 888", 4);
        k.save().unwrap();
        let again = Kept::load(dir.path());
        assert!(again.on("hide_dialpad_numbers"));
        assert_eq!(again.text("talk_start_tab"), "CONTACTS");
        assert_eq!(
            talk::notes::note(&again.notes, "12", 1000).as_deref(),
            Some("Ring back")
        );
        assert_eq!(again.groups.share_of("Family"), "household");
        assert!(again.opened);
        assert_eq!(again.not_scam, vec!["400999888".to_string()]);
    }

    #[test]
    fn two_copies_keep_each_others_changes() {
        let dir = tempfile::tempdir().unwrap();
        let mut screens = Kept::load(dir.path());
        let mut phone = Kept::load(dir.path());
        phone.set("plenty_talk_backup", "every", json!("WEEKLY"));
        phone.save().unwrap();
        screens.set(MAIN, "talk_start_tab", json!("CONTACTS"));
        screens.save().unwrap();
        let again = Kept::load(dir.path());
        assert_eq!(
            again.get("plenty_talk_backup", "every"),
            Some(json!("WEEKLY"))
        );
        assert_eq!(again.text("talk_start_tab"), "CONTACTS");
    }

    #[test]
    fn colours_and_reports_in_the_store() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::load(dir.path());
        assert!(k.set_colour("0r4-ABC", Some("#e8735a"), 1));
        assert_eq!(
            k.colours().get("0r4-ABC").map(String::as_str),
            Some("#E8735A")
        );
        assert!(k.set_colour("0r4-ABC", None, 2));
        assert!(k.colours().is_empty());
        assert!(k.report_scam("0400 999 888", 3));
        assert_eq!(k.scam_own().reported, vec!["400999888".to_string()]);
        // before joining the id is the digits; reported again, still one report
        assert!(k
            .store
            .as_ref()
            .unwrap()
            .get(coll::SCAM, "400999888")
            .unwrap()
            .is_some());
        assert!(k.report_scam("+61 400 999 888", 4));
        assert_eq!(k.store.as_ref().unwrap().list(coll::SCAM).unwrap().len(), 1);
    }

    #[test]
    fn scam_reports_go_under_the_persons_id_and_not_a_scam_takes_them_away() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        crate::sync::set_person(&mut k, "per_aaaaaaaa");
        assert!(k.report_scam("0412 345 678", 3));
        let st = k.store.as_ref().unwrap();
        let r = st
            .get(coll::SCAM, "per_aaaaaaaa.scam.412345678")
            .unwrap()
            .unwrap();
        assert_eq!(r.data["number"], "412345678");
        // one the server sent (another of the person's phones), with a rev: Not a scam deletes it, so it goes there too
        st.take_in(&plenty_store::TakenIn {
            collection: coll::SCAM.into(),
            id: "per_aaaaaaaa.scam.298765432".into(),
            rev: 7,
            deleted: false,
            deleted_at: None,
            waiting: false,
            data: json!({"number": "298765432", "at": 1}),
        })
        .unwrap();
        assert_eq!(k.scam_own().reported, vec!["298765432", "412345678"]);
        k.mark_not_scam("02 9876 5432", 9);
        k.mark_not_scam("0412 345 678", 9);
        assert!(k.scam_own().reported.is_empty());
        let st = k.store.as_ref().unwrap();
        assert!(st
            .get(coll::SCAM, "per_aaaaaaaa.scam.412345678")
            .unwrap()
            .is_none());
        assert!(st
            .get(coll::SCAM, "per_aaaaaaaa.scam.298765432")
            .unwrap()
            .is_some_and(|r| r.deleted));
    }

    #[test]
    fn a_damaged_file_is_a_fresh_start() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(STATE_FILE), "{not json").unwrap();
        let k = Kept::load(dir.path());
        assert!(!k.opened);
        assert!(k.on("dialpad_beeps"));
    }
}
