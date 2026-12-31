//! Backups on Android (handover §9.3, family answer 20): the .zip of contacts, call history and texts, into the folder
//! the person picked, daily or weekly (daily to start), the newest 7 (or 4, or the person's choice) kept, locked with
//! the backup password when one is set; Back up now; and Your data's Export everything (the share sheet) and Bring
//! in a backup (the file picker, through `talk_logic::backups::read`; a locked one asks for its password).

use plenty_shell::files::{self, Pick, TreeFolder};
use plenty_shell::phone::Phone as ShellPhone;
use plenty_shell::rows;
use plenty_shell::telecom;
use plenty_sync::phone::folder::Folder;
use serde_json::json;
use talk_logic::backups::{self, Parts};
use talk_logic::kept::Kept;
use talk_logic::w;

use talk_logic::backups::FILE;

/// The background job that makes the backups when they're due (twice a day, as the family's apps).
const JOB: &str = "talk_backup";

/// A locked backup brought in, waiting for its password.
static WAITING: std::sync::Mutex<Option<Vec<u8>>> = std::sync::Mutex::new(None);

fn kept(p: &ShellPhone) -> Kept {
    Kept::load(&p.files().unwrap_or_else(std::env::temp_dir).join("talk"))
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn text(k: &Kept, key: &str) -> String {
    k.get(FILE, key)
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// Everything for a backup, from Android's stores.
pub(crate) fn parts(p: &ShellPhone, k: &Kept) -> Parts {
    let groups = rows::query(p, &talk_logic::rows::groups_query())
        .map(|r| talk_logic::rows::groups_from_rows(&r))
        .unwrap_or_default();
    let colours = k.colours();
    let contacts = rows::query(p, &talk_logic::rows::contacts_query())
        .map(|r| talk_logic::rows::contacts_from_rows(&r, &groups))
        .unwrap_or_default()
        .into_iter()
        .map(|pc| {
            let mut c = pc.contact;
            c.colour = colours.get(&pc.lookup).cloned();
            c
        })
        .collect();
    let calls = plenty_shell::rows::parse_rows(&telecom::call_log(p, 20_000))
        .iter()
        .map(|r| {
            let s = |key: &str| {
                r.get(key)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string()
            };
            let n = |key: &str| r.get(key).and_then(|v| v.as_i64()).unwrap_or(0);
            backup_call(
                &s("id"),
                &s("number"),
                &s("name"),
                n("start"),
                n("duration"),
                n("type"),
            )
        })
        .collect();
    let q = plenty_shell::rows::Query::new(plenty_shell::texting::address::SMS)
        .columns(&[
            "_id",
            "thread_id",
            "address",
            "type",
            "body",
            "date",
            "read",
            "sub_id",
        ])
        .max(100_000);
    let texts = rows::query(p, &q)
        .map(|r| talk_logic::rows::texts_from_rows(&r))
        .unwrap_or_default()
        .iter()
        .map(backups::sms_of)
        .collect();
    Parts {
        contacts,
        calls,
        texts,
        bin: talk_logic::bin::entries(k, now()),
        checkins: talk_logic::checkin::all(k),
    }
}

fn backup_call(
    id: &str,
    number: &str,
    name: &str,
    start: i64,
    duration: i64,
    kind: i64,
) -> talk::backup::RecentCall {
    talk::backup::RecentCall {
        id: id.parse().unwrap_or(0),
        phone_number: number.into(),
        name: if name.is_empty() {
            number.into()
        } else {
            name.into()
        },
        start,
        duration,
        kind,
        unknown: name.is_empty(),
        ..talk::backup::RecentCall::default()
    }
}

fn stamp(at: i64) -> String {
    let secs = at / 1000;
    let days = secs.div_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    let mins = secs.rem_euclid(86_400) / 60;
    format!("{y}-{m:02}-{d:02}-{:02}{:02}", mins / 60, mins % 60)
}

/// One backup into the picked folder now; the newest 7 kept there.
fn back_up(p: &ShellPhone) -> Result<(), String> {
    let mut k = kept(p);
    let tree = text(&k, "tree_folder");
    if tree.is_empty() {
        return Err(w("talk_backup_no_folder"));
    }
    let password = plenty_shell::secret::backup_password(p);
    let zip = backups::lock(&backups::write(&parts(p, &k))?, password.as_deref())?;
    let app =
        talk::flavour::Flavour::from_package(&plenty_shell::phone::package(p).unwrap_or_default())
            .id();
    let mut name = talk::backup::file_name(app, &stamp(now()));
    if password.is_some() {
        name.push_str(backups::LOCKED);
    }
    let folder = TreeFolder::new(p, &tree);
    let result = folder
        .write(None, &name)
        .and_then(|mut f| std::io::Write::write_all(&mut f, &zip))
        .map_err(|_| w("talk_backup_failed"));
    if result.is_ok() {
        let names = folder
            .list(None)
            .map(|l| l.into_iter().map(|x| x.name).collect())
            .unwrap_or_default();
        for old in backups::to_remove(names, app, backups::keep(&k)) {
            let _ = folder.remove(None, &old);
        }
        k.set(FILE, "last_backup", json!(now()));
        k.set(FILE, "last_problem", json!(""));
    } else if let Err(e) = &result {
        k.set(FILE, "last_problem", json!(e));
    }
    let _ = k.save();
    result
}

/// The background job on while backups are, off when they're not.
fn schedule(p: &ShellPhone, k: &Kept) {
    use talk_logic::backups::Every;
    if backups::every(k) == Every::Off || text(k, "tree_folder").is_empty() {
        let _ = plenty_shell::background::cancel(p, JOB);
    } else {
        let _ = plenty_shell::background::schedule(
            p,
            JOB,
            plenty_shell::background::When::Every(360),
            false,
        );
    }
}

/// A backup when one is due (how often it's set, and a folder picked).
pub fn when_due(p: &ShellPhone) {
    let k = kept(p);
    if !text(&k, "tree_folder").is_empty() && backups::due_now(&k, now()) {
        if let Err(e) = back_up(p) {
            p.log(&format!("backup: problem ({} words)", e.split(' ').count()));
        }
    }
}

/// The Backups page.
pub fn page(p: &ShellPhone, id: &str) -> Option<plenty_ui::settings::Page> {
    if id == plenty_ui::settings::ids::YOUR_DATA {
        return Some(plenty_ui::settings::your_data(Vec::new()));
    }
    if id != plenty_ui::settings::ids::BACKUPS {
        return None;
    }
    use talk_logic::backups::Every;
    let k = kept(p);
    let tree = text(&k, "tree_folder");
    Some(plenty_ui::settings::backups(
        &plenty_ui::settings::Backups {
            folder: (!tree.is_empty())
                .then(|| tree.rsplit("%3A").next().unwrap_or("").replace("%2F", "/")),
            every: match backups::every(&k) {
                Every::Off => "OFF",
                Every::Daily => "DAILY",
                Every::Weekly => "WEEKLY",
            }
            .into(),
            password: plenty_shell::secret::has_backup_password(p),
            joined: false,
            to_connect: false,
            last: k
                .get(FILE, "last_backup")
                .and_then(|v| v.as_i64())
                .unwrap_or(0),
            now: now(),
            problem: Some(text(&k, "last_problem")).filter(|x| !x.is_empty()),
            keep: backups::keep(&k),
        },
    ))
}

/// A choice on the Backups page (how often, how many kept); false when it isn't one.
pub fn choose(p: &ShellPhone, key: &str, value: &plenty_ui::settings::Value) -> bool {
    use plenty_ui::settings::Value as V;
    let v = match value {
        V::Text(t) => json!(t),
        V::Int(n) => json!(n),
        V::Bool(b) => json!(b),
    };
    let mut k = kept(p);
    if !backups::choose(&mut k, key, &v) {
        return false;
    }
    let _ = k.save();
    schedule(p, &k);
    true
}

/// The backup password set (or with None, forgotten); or a locked backup brought in opened with the password typed.
pub fn password(p: &'static ShellPhone, what: &str, typed: Option<&str>) -> String {
    match what {
        "open_backup" => {
            let bytes = WAITING.lock().ok().and_then(|mut w| w.take());
            match (bytes, typed) {
                (Some(bytes), Some(pw)) => match backups::read_locked(&bytes, pw) {
                    Ok(parts) => opened(parts),
                    Err(e) => {
                        if let Ok(mut w) = WAITING.lock() {
                            *w = Some(bytes);
                        }
                        e
                    }
                },
                _ => String::new(),
            }
        }
        _ => match plenty_shell::secret::set_backup_password(p, typed) {
            Ok(()) => w("plenty_settings_saved"),
            Err(e) => e,
        },
    }
}

/// Whether `id` is one of the Backups and Your data rows handled here.
pub fn is_action(id: &str) -> bool {
    matches!(
        id,
        "backup_folder"
            | "backup_now"
            | "choose_export"
            | "export_everything"
            | "choose_import"
            | "move_share"
            | "move_save"
            | "move_from_file"
    )
}

/// Everything, as one backup file (its name and the .zip): Export everything and Transfer between devices.
pub fn everything(p: &ShellPhone) -> Result<(String, Vec<u8>), String> {
    let k = kept(p);
    let zip = backups::write(&parts(p, &k))?;
    let name = talk::backup::file_name(
        talk::flavour::Flavour::from_package(&plenty_shell::phone::package(p).unwrap_or_default())
            .id(),
        &stamp(now()),
    );
    Ok((name, zip))
}

/// An opened backup: Plenty Core's choose page shows what's in it (all ticked), and only what's ticked is brought
/// in ([`bring_in_chosen`]). Nothing to say yet.
fn opened(parts: Parts) -> String {
    let _ = slint::invoke_from_event_loop(move || {
        crate::more::with_app(|w, p, u| crate::more::choose_import(w, p, u, parts));
    });
    String::new()
}

/// What was chosen of an opened backup, brought in: the words to show.
pub fn bring_in_chosen(p: &ShellPhone, parts: &Parts) -> String {
    bring_in(p, parts)
}

/// What was chosen to export, as one backup file to the share sheet: the words to show.
pub fn export_chosen(p: &ShellPhone, parts: &Parts) -> String {
    let zip = match backups::write(parts) {
        Ok(z) => z,
        Err(e) => return e,
    };
    let name = talk::backup::file_name(
        talk::flavour::Flavour::from_package(&plenty_shell::phone::package(p).unwrap_or_default())
            .id(),
        &stamp(now()),
    );
    let ok = files::shared_file(p, &name)
        .filter(|path| std::fs::write(path, &zip).is_ok())
        .is_some_and(|path| files::share_file(p, &path, "application/zip", &name).is_ok());
    if ok {
        String::new()
    } else {
        w("talk_backup_failed")
    }
}

/// A whole file brought in (a backup picked, or what another device sent): a locked one opens with the backup
/// password kept here, else it waits and its password is asked for. Gives the words to show.
pub fn bring_in_bytes(p: &ShellPhone, bytes: Vec<u8>) -> String {
    if backups::is_locked(&bytes) {
        let unlocked = plenty_shell::secret::backup_password(p)
            .and_then(|pw| backups::read_locked(&bytes, &pw).ok());
        return match unlocked {
            Some(parts) => opened(parts),
            None => {
                if let Ok(mut w) = WAITING.lock() {
                    *w = Some(bytes);
                }
                backups::ASK_PASSWORD.to_string()
            }
        };
    }
    // a file from another app (T19, 0.25.6): a contact file or spreadsheet, SMS Backup & Restore, Fossify's, QKSMS's
    if !bytes.starts_with(b"PK") {
        if let Some(read) = talk_logic::bring_in::read(&bytes) {
            return match read {
                Ok(parts) => opened(parts),
                Err(e) => e,
            };
        }
    }
    match backups::read(&bytes) {
        Ok(parts) => opened(parts),
        Err(e) => e,
    }
}

/// A Backups or Your data row; `done` gets the words to show.
pub fn action(p: &'static ShellPhone, id: &str, done: Box<dyn FnOnce(String) + Send>) -> bool {
    match id {
        "backup_folder" => {
            let _ = files::pick(p, &Pick::Folder, move |got| {
                if let Some(tree) = got {
                    let mut k = kept(p);
                    k.set(FILE, "tree_folder", json!(tree));
                    // a folder chosen starts daily backups (family answer 20), unless they're set already
                    if backups::every(&k) == backups::Every::Off {
                        backups::choose(&mut k, "every", &json!("DAILY"));
                    }
                    let _ = k.save();
                    schedule(p, &k);
                }
                done(String::new());
            });
        }
        // no folder yet: Back up now asks where first (Android's folder picker), then backs up there
        "backup_now" if text(&kept(p), "tree_folder").is_empty() => {
            let _ = files::pick(p, &Pick::Folder, move |got| {
                let Some(tree) = got else {
                    done(w("talk_backup_no_folder"));
                    return;
                };
                let mut k = kept(p);
                k.set(FILE, "tree_folder", json!(tree));
                let _ = k.save();
                schedule(p, &k);
                std::thread::spawn(move || {
                    done(match back_up(p) {
                        Ok(()) => w("talk_backup_done"),
                        Err(e) => e,
                    });
                });
            });
        }
        "backup_now" => {
            std::thread::spawn(move || {
                done(match back_up(p) {
                    Ok(()) => w("talk_backup_done"),
                    Err(e) => e,
                });
            });
        }
        // Your data's Export everything and Transfer between devices' Share: the share sheet
        "choose_export" | "export_everything" | "move_share" => match everything(p) {
            Ok((name, zip)) => {
                let ok = files::shared_file(p, &name)
                    .filter(|path| std::fs::write(path, &zip).is_ok())
                    .is_some_and(|path| {
                        files::share_file(p, &path, "application/zip", &name).is_ok()
                    });
                done(if ok {
                    String::new()
                } else {
                    w("talk_backup_failed")
                });
            }
            Err(e) => done(e),
        },
        // Transfer between devices' Save to a folder: everything, to a file where the person chooses
        "move_save" => match everything(p) {
            Ok((name, zip)) => {
                let shown = name.clone();
                let _ = files::pick(
                    p,
                    &Pick::Create("application/zip".into(), name),
                    move |got| {
                        let ok = got.is_some_and(|address| files::write(p, &address, &zip).is_ok());
                        done(if ok {
                            talk_logic::fill("plenty_move_saved", &[&shown])
                        } else {
                            String::new()
                        });
                    },
                );
            }
            Err(e) => done(e),
        },
        // Bring in a backup, and Transfer between devices' From a file
        "choose_import" | "move_from_file" => {
            let _ = files::pick(p, &Pick::Open("*/*".into()), move |got| {
                let bytes = got.and_then(|a| files::read(p, &a).ok());
                let Some(bytes) = bytes else {
                    done(String::new());
                    return;
                };
                done(bring_in_bytes(p, bytes));
            });
        }
        _ => return false,
    }
    true
}

/// Brings a backup's contacts in (each once: a contact already here by name and numbers is left). Calls and texts
/// go in too while the app is the default phone and texting app; until it is they're kept, said, and brought in
/// once it is ([`bring_in_waiting`]). The backup's bin goes back in the bin.
fn bring_in(p: &ShellPhone, parts: &Parts) -> String {
    let groups = rows::query(p, &talk_logic::rows::groups_query())
        .map(|r| talk_logic::rows::groups_from_rows(&r))
        .unwrap_or_default();
    let here = rows::query(p, &talk_logic::rows::contacts_query())
        .map(|r| talk_logic::rows::contacts_from_rows(&r, &groups))
        .unwrap_or_default();
    let key = |c: &talk::records::Contact| {
        talk::records::key(
            &c.given,
            &c.family,
            &c.phones.iter().map(|x| x.value.clone()).collect::<Vec<_>>(),
            &c.emails.iter().map(|x| x.value.clone()).collect::<Vec<_>>(),
        )
    };
    let have: Vec<String> = here.iter().map(|pc| key(&pc.contact)).collect();
    let by_name: std::collections::BTreeMap<String, i64> =
        groups.into_iter().map(|(id, n)| (n, id)).collect();
    let mut added = 0;
    // in the phone's default account for new contacts (Android 16 may hide one in none where that's Google)
    let account = plenty_shell::contacts::default_account(p)
        .map(|a| (a.name, a.kind))
        .unwrap_or_default();
    // several to a write, at most a batch's rows (0.24.8: thousands at once); a refused write is tried one by one
    let have: std::collections::HashSet<String> = have.into_iter().collect();
    let each: Vec<Vec<plenty_shell::rows::Op>> = parts
        .contacts
        .iter()
        .filter(|c| !have.contains(&key(c)))
        .map(|c| {
            let mut ops = talk_logic::rows::insert_ops_in(c, &by_name, (&account.0, &account.1));
            ops.extend(talk_logic::rows::photo_ops(None, c.photo.as_deref()));
            ops
        })
        .collect();
    // a photo is a big row: it counts for many, so a write stays well under Android's limit
    let sizes: Vec<usize> = each
        .iter()
        .map(|ops| ops.len() + if has_photo(ops) { 150 } else { 0 })
        .collect();
    for part in talk_logic::bulk::batches(&sizes, talk_logic::bulk::CHUNK) {
        let Some(these) = each.get(part) else {
            continue;
        };
        let all = talk_logic::bulk::joined(these);
        if rows::batch(p, talk_logic::rows::CONTACTS_AUTHORITY, &all).is_some() {
            added += these.len();
        } else {
            for ops in these {
                if rows::batch(p, talk_logic::rows::CONTACTS_AUTHORITY, ops).is_some() {
                    added += 1;
                }
            }
        }
    }
    let calls: Vec<serde_json::Value> = parts
        .calls
        .iter()
        .map(|c| json!({"number": c.phone_number, "type": c.kind, "start": c.start, "duration": c.duration}))
        .collect();
    let texts = backups::sms_rows(&parts.texts);
    let mut later = read_waiting(p);
    if telecom::holds(p, telecom::Role::Dialer) {
        added += add_calls(p, calls);
    } else {
        later.calls.extend(calls);
    }
    if telecom::holds(p, telecom::Role::Sms) {
        added += add_texts(p, texts);
    } else {
        later.texts.extend(texts);
    }
    write_waiting(p, &later);
    added += talk_logic::bin::bring_in(&kept(p), &parts.bin, now());
    // It's been a while (0.24.7): each person's comes in once, this phone reminding, and the reminders are set again
    if !parts.checkins.is_empty() {
        let mut k = kept(p);
        let me = talk_logic::checkin::me(&mut k, now());
        let brought = talk_logic::checkin::bring_in(&mut k, &parts.checkins, &me, now());
        if brought > 0 && k.save().is_ok() {
            added += brought;
            crate::android::plan_texts(p, &talk_logic::scheduled::plan(&k));
        }
    }
    let mut said = vec![talk_logic::fill("talk_added", &[&added.to_string()])];
    let app =
        talk::flavour::Flavour::from_package(&plenty_shell::phone::package(p).unwrap_or_default())
            .name();
    if !later.calls.is_empty() {
        said.push(talk_logic::fill(
            "talk_calls_need_role",
            &[&later.calls.len().to_string(), app],
        ));
    }
    if !later.texts.is_empty() {
        said.push(talk_logic::fill(
            "talk_texts_need_role",
            &[&later.texts.len().to_string(), app],
        ));
    }
    said.join(" ")
}

/// Whether a contact's rows carry a photo.
fn has_photo(ops: &[plenty_shell::rows::Op]) -> bool {
    ops.iter().any(|o| {
        o.values
            .get("mimetype")
            .is_some_and(|m| m == talk_logic::rows::mime::PHOTO)
    })
}

/// Calls from a backup, each once (one already in the call log at the same moment is left). How many went in.
fn add_calls(p: &ShellPhone, calls: Vec<serde_json::Value>) -> usize {
    if calls.is_empty() {
        return 0;
    }
    let mut known: std::collections::HashSet<i64> =
        plenty_shell::rows::parse_rows(&telecom::call_log(p, 20_000))
            .iter()
            .filter_map(|r| r.get("start").and_then(|v| v.as_i64()))
            .collect();
    let new: Vec<serde_json::Value> = calls
        .into_iter()
        .filter(|c| known.insert(c.get("start").and_then(|v| v.as_i64()).unwrap_or(0)))
        .collect();
    if new.is_empty() {
        return 0;
    }
    // one bulk insert (Plenty Core 0.34.6), 500 at a time
    telecom::add_calls(p, &serde_json::Value::Array(new).to_string())
        .map_or(0, |ids| ids.iter().filter(|id| id.is_some()).count())
}

/// Texts from a backup ([`backups::sms_rows`]) into Android's SMS store, each once (0.24.6: they were left out). How
/// many went in.
fn add_texts(p: &ShellPhone, texts: Vec<serde_json::Map<String, serde_json::Value>>) -> usize {
    if texts.is_empty() {
        return 0;
    }
    let q = plenty_shell::rows::Query::new(plenty_shell::texting::address::SMS)
        .columns(&["_id", "thread_id", "address", "type", "body", "date"])
        .max(100_000);
    let here = rows::query(p, &q)
        .map(|r| talk_logic::rows::texts_from_rows(&r))
        .unwrap_or_default();
    let rows: Vec<serde_json::Value> = backups::new_sms_rows(texts, &here)
        .into_iter()
        .map(|t| {
            let n = |key: &str| t.get(key).and_then(|v| v.as_i64()).unwrap_or(0);
            json!({
                "address": t.get("address").and_then(|v| v.as_str()).unwrap_or(""),
                "type": n("type"),
                "date": n("date"),
                "body": t.get("body").and_then(|v| v.as_str()).unwrap_or(""),
                "read": n("read") != 0,
                "seen": true,
                "sub": t.get("sub_id").and_then(|v| v.as_i64()).unwrap_or(-1),
            })
        })
        .collect();
    if rows.is_empty() {
        return 0;
    }
    // one bulk insert (Plenty Core 0.34.6): each number's conversation looked up once, 500 at a time
    let added = plenty_shell::texting::add_texts(p, &serde_json::Value::Array(rows).to_string())
        .map_or(0, |ids| ids.iter().filter(|id| id.is_some()).count());
    p.log(&format!("backups: {added} texts brought in"));
    added
}

/// Calls and texts brought in from a backup before the app could write them, kept until it can.
#[derive(Default)]
struct Later {
    calls: Vec<serde_json::Value>,
    texts: Vec<serde_json::Map<String, serde_json::Value>>,
}

const LATER_FILE: &str = "brought-in-waiting.json";

fn later_path(p: &ShellPhone) -> Option<std::path::PathBuf> {
    p.files().map(|f| f.join("talk").join(LATER_FILE))
}

fn read_waiting(p: &ShellPhone) -> Later {
    let v: serde_json::Value = later_path(p)
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    Later {
        calls: v
            .get("calls")
            .and_then(|c| c.as_array())
            .cloned()
            .unwrap_or_default(),
        texts: v
            .get("texts")
            .and_then(|t| t.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_object().cloned()).collect())
            .unwrap_or_default(),
    }
}

fn write_waiting(p: &ShellPhone, later: &Later) {
    let Some(path) = later_path(p) else {
        return;
    };
    if later.calls.is_empty() && later.texts.is_empty() {
        let _ = std::fs::remove_file(path);
        return;
    }
    let v = json!({"calls": later.calls, "texts": later.texts});
    let _ = std::fs::write(path, v.to_string());
}

/// A backup's calls and texts that waited for the app to be the default phone and texting app, brought in now that
/// it is (each once). How many went in.
pub fn bring_in_waiting(p: &ShellPhone) -> usize {
    let mut later = read_waiting(p);
    if later.calls.is_empty() && later.texts.is_empty() {
        return 0;
    }
    let mut added = 0;
    if !later.calls.is_empty() && telecom::holds(p, telecom::Role::Dialer) {
        added += add_calls(p, std::mem::take(&mut later.calls));
    }
    if !later.texts.is_empty() && telecom::holds(p, telecom::Role::Sms) {
        added += add_texts(p, std::mem::take(&mut later.texts));
    }
    write_waiting(p, &later);
    added
}
