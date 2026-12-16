//! Backups on Android (handover §9.3, family answer 20): the .zip of contacts, call history and texts, into the folder
//! the person picked, one a day when that's on, the newest 7 kept; Back up now; and Your data's Export everything
//! (the share sheet) and Bring in a backup (the file picker, through `talk_logic::backups::read`).

use plenty_shell::files::{self, Pick, TreeFolder};
use plenty_shell::phone::Phone as ShellPhone;
use plenty_shell::rows;
use plenty_shell::telecom;
use plenty_sync::phone::folder::Folder;
use serde_json::json;
use talk_logic::backups::{self, Parts};
use talk_logic::kept::Kept;
use talk_logic::w;

/// 0.20.4's backup settings file (`plenty_talk_backup.xml`), taken over as it is.
const FILE: &str = "plenty_talk_backup";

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
fn parts(p: &ShellPhone, k: &Kept) -> Parts {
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
    let zip = backups::write(&parts(p, &k))?;
    let app =
        talk::flavour::Flavour::from_package(&plenty_shell::phone::package(p).unwrap_or_default())
            .id();
    let name = talk::backup::file_name(app, &stamp(now()));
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
        for old in backups::to_remove(names, app, 7) {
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

/// A backup when one is due (daily on and a folder picked).
pub fn when_due(p: &ShellPhone) {
    let k = kept(p);
    let daily = k
        .get(FILE, "daily")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let last = k
        .get(FILE, "last_backup")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    if daily && !text(&k, "tree_folder").is_empty() && backups::due(last, now()) {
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
    let k = kept(p);
    let tree = text(&k, "tree_folder");
    let daily = k
        .get(FILE, "daily")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    Some(plenty_ui::settings::backups(
        &plenty_ui::settings::Backups {
            folder: (!tree.is_empty())
                .then(|| tree.rsplit("%3A").next().unwrap_or("").replace("%2F", "/")),
            every: if daily { "day".into() } else { "never".into() },
            password: false,
            joined: false,
            to_connect: false,
            last: k
                .get(FILE, "last_backup")
                .and_then(|v| v.as_i64())
                .unwrap_or(0),
            now: now(),
            problem: Some(text(&k, "last_problem")).filter(|x| !x.is_empty()),
            keep: 7,
        },
    ))
}

/// Whether `id` is one of the Backups and Your data rows handled here.
pub fn is_action(id: &str) -> bool {
    matches!(
        id,
        "backup_folder" | "backup_now" | "choose_export" | "export_everything" | "choose_import"
    )
}

/// A Backups or Your data row; `done` gets the words to show.
pub fn action(p: &'static ShellPhone, id: &str, done: Box<dyn FnOnce(String) + Send>) -> bool {
    match id {
        "backup_folder" => {
            let _ = files::pick(p, &Pick::Folder, move |got| {
                if let Some(tree) = got {
                    let mut k = kept(p);
                    k.set(FILE, "tree_folder", json!(tree));
                    k.set(FILE, "daily", json!(true));
                    let _ = k.save();
                }
                done(String::new());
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
        "choose_export" | "export_everything" => {
            let k = kept(p);
            match backups::write(&parts(p, &k)) {
                Ok(zip) => {
                    let name = talk::backup::file_name(
                        talk::flavour::Flavour::from_package(
                            &plenty_shell::phone::package(p).unwrap_or_default(),
                        )
                        .id(),
                        &stamp(now()),
                    );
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
            }
        }
        "choose_import" => {
            let _ = files::pick(p, &Pick::Open("*/*".into()), move |got| {
                let bytes = got.and_then(|a| files::read(p, &a).ok());
                let Some(bytes) = bytes else {
                    done(String::new());
                    return;
                };
                done(match backups::read(&bytes) {
                    Ok(parts) => bring_in(p, &parts),
                    Err(e) => e,
                });
            });
        }
        _ => return false,
    }
    true
}

/// Brings a backup's contacts in (each once: a contact already here by name and numbers is left). Calls and texts
/// go in too while the app is the default phone and texting app.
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
    for c in &parts.contacts {
        if have.contains(&key(c)) {
            continue;
        }
        let mut ops = talk_logic::rows::insert_ops(c, &by_name);
        ops.extend(talk_logic::rows::photo_ops(None, c.photo.as_deref()));
        if rows::batch(p, talk_logic::rows::CONTACTS_AUTHORITY, &ops).is_some() {
            added += 1;
        }
    }
    if telecom::holds(p, telecom::Role::Dialer) {
        let known: Vec<i64> = plenty_shell::rows::parse_rows(&telecom::call_log(p, 20_000))
            .iter()
            .filter_map(|r| r.get("start").and_then(|v| v.as_i64()))
            .collect();
        for c in parts.calls.iter().filter(|c| !known.contains(&c.start)) {
            let j = json!({"number": c.phone_number, "type": c.kind, "start": c.start, "duration": c.duration});
            if !telecom::add_call(p, &j.to_string()).is_empty() {
                added += 1;
            }
        }
    }
    talk_logic::fill("talk_added", &[&added.to_string()])
}
