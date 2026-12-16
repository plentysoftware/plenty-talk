//! On Android: the app's start, the shell's hooks (the Talk family's `telecom` events: calls, screening, texts
//! arriving, quick replies, roles; notification buttons; background work) and the phone's side of
//! [`crate::AppPhone`], all through Plenty Core's shell. Nothing personal is logged.

use std::path::PathBuf;
use std::rc::Rc;

use plenty_shell::phone::Phone as ShellPhone;
use plenty_shell::rows::{self, Query};
use plenty_shell::telecom::{self, CallsNow, Event, Role, Screen, Sent, SmsIn};
use plenty_shell::texting::{self, Outgoing};
use plenty_sync::calendar_bridge::Zone as _;
use serde_json::{json, Map};
use talk::flavour::Flavour;
use talk_logic::kept::Kept;
use talk_logic::{answers, w};

use crate::{AppPhone, TalkWindow};

/// The shell's phone, as the screens ask of it.
struct Android(&'static ShellPhone);

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn kept(p: &ShellPhone) -> Kept {
    Kept::load(&p.files().unwrap_or_else(std::env::temp_dir).join("talk"))
}

fn flavour(p: &ShellPhone) -> Flavour {
    Flavour::from_package(&plenty_shell::phone::package(p).unwrap_or_default())
}

/// The phone's country calling code from the SIM's country (Australia when not known).
fn calling_code(p: &ShellPhone) -> String {
    match telecom::sim_country(p).to_lowercase().as_str() {
        "us" | "ca" => "1",
        "nz" => "64",
        "gb" => "44",
        "ie" => "353",
        "in" => "91",
        "de" => "49",
        "fr" => "33",
        _ => "61",
    }
    .into()
}

/// A contact's name for a number (Android's own phone lookup), if it's a contact.
fn name_of(p: &ShellPhone, number: &str) -> Option<String> {
    let n = talk::numbers::dialable(number)
        .replace('+', "%2B")
        .replace('#', "%23");
    if n.is_empty() {
        return None;
    }
    let q = Query::new(&format!("content://com.android.contacts/phone_lookup/{n}"))
        .columns(&["display_name"])
        .max(1);
    rows::query(p, &q)?
        .first()
        .and_then(|r| r.get("display_name"))
        .and_then(|v| v.as_str())
        .map(str::to_string)
}

fn send(p: &ShellPhone, to: &str, body: &str) -> bool {
    let thread = texting::thread(p, &[to.to_string()]).unwrap_or(0);
    let values = talk_logic::rows::outbox_values(to, body, now(), -1, thread);
    let id = rows::insert(p, "content://sms/outbox", &values).unwrap_or_default();
    let k = kept(p);
    texting::send(
        p,
        &Outgoing {
            address: to.into(),
            body: body.into(),
            sub: -1,
            id,
            delivery: k.on("enable_delivery_reports"),
        },
    )
}

impl AppPhone for Android {
    fn package(&self) -> String {
        plenty_shell::phone::package(self.0).unwrap_or_default()
    }
    fn now(&self) -> i64 {
        now()
    }
    fn offset(&self, at: i64) -> i64 {
        plenty_shell::zone::PhoneZone::new(self.0).offset(at)
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
    fn files(&self) -> Option<PathBuf> {
        self.0.files()
    }
    fn app_dir(&self) -> Option<PathBuf> {
        self.0.files().and_then(|f| f.parent().map(PathBuf::from))
    }
    fn country_code(&self) -> String {
        calling_code(self.0)
    }
    fn query(&self, q: &Query) -> Option<Vec<rows::Row>> {
        rows::query(self.0, q)
    }
    fn call_log(&self, max: i32) -> String {
        telecom::call_log(self.0, max)
    }
    fn calls_now(&self) -> CallsNow {
        telecom::calls(self.0)
    }
    fn place_call(&self, number: &str) -> bool {
        telecom::place_call(self.0, number, "")
    }
    fn act(&self, id: &str, what: &str, key: &str) -> bool {
        if what == "silence" {
            // Silence: the ringing stops, the call stays (Android's own silence for the default phone app)
            return telecom::act(self.0, id, "keyup", key);
        }
        telecom::act(self.0, id, what, key)
    }
    fn mute(&self, on: bool) {
        telecom::mute(self.0, on);
    }
    fn route(&self, to: &str) {
        telecom::route(self.0, to);
    }
    fn holds(&self, role: Role) -> bool {
        telecom::holds(self.0, role)
    }
    fn ask_role(&self, role: Role) {
        telecom::ask_role(self.0, role);
    }
    fn open_default_apps(&self) {
        telecom::open_default_apps(self.0);
    }
    fn send_text(&self, to: &str, body: &str) -> bool {
        send(self.0, to, body)
    }
    fn open_link(&self, link: &str) {
        let _ = plenty_shell::files::open_link(self.0, link);
    }
    fn ask(&self, permissions: &[&str]) {
        let _ = plenty_shell::permission::ask(self.0, permissions);
    }
    fn voicemail(&self) -> String {
        telecom::voicemail_number(self.0)
    }
    fn over_lock(&self, on: bool) {
        let _ = plenty_shell::screen::over_lock(self.0, on);
    }
    fn batch(&self, authority: &str, ops: &[rows::Op]) -> bool {
        rows::batch(self.0, authority, ops).is_some()
    }
    fn insert(&self, uri: &str, values: &Map<String, serde_json::Value>) -> bool {
        rows::insert(self.0, uri, values).is_some()
    }
    fn pick_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let p: &'static ShellPhone = self.0;
        let _ = plenty_shell::files::pick(p, &plenty_shell::files::Pick::Image, move |got| {
            then(
                got.and_then(|address| plenty_shell::files::read(p, &address).ok())
                    .filter(|b| b.len() < 64 * 1024 * 1024),
            );
        });
    }
    fn read_bytes(&self, uri: &str, max: i32) -> Option<Vec<u8>> {
        rows::read(self.0, uri, max).and_then(|t| talk_logic::rows::unbase64(&t))
    }
    fn update(&self, uri: &str, values: &Map<String, serde_json::Value>) -> bool {
        rows::update(self.0, uri, values, "", &[]).is_some()
    }
    fn play_audio(&self, name: &str, bytes: &[u8], title: &str) -> bool {
        let Some(path) = plenty_shell::files::shared_file(self.0, name) else {
            return false;
        };
        std::fs::write(&path, bytes).is_ok()
            && plenty_shell::media::play(
                self.0,
                &path.to_string_lossy(),
                &plenty_shell::media::Play {
                    title: title.into(),
                    speed: 1.0,
                    looping: false,
                    mute: false,
                    start_ms: 0,
                },
            )
    }
    fn block(&self, number: &str, on: bool) -> bool {
        telecom::block(self.0, number, on)
    }
    fn blocked(&self) -> Option<Vec<String>> {
        telecom::blocked(self.0)
    }
    fn carrier(&self) -> String {
        telecom::carrier(self.0)
    }
    fn pick_file(&self, mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let p: &'static ShellPhone = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open(mime.into()),
            move |got| {
                then(
                    got.and_then(|address| plenty_shell::files::read(p, &address).ok())
                        .filter(|b| b.len() < 64 * 1024 * 1024),
                );
            },
        );
    }
    fn insert_uri(&self, uri: &str, values: &Map<String, serde_json::Value>) -> Option<String> {
        rows::insert(self.0, uri, values)
    }
    fn write_bytes(&self, uri: &str, bytes: &[u8]) -> bool {
        rows::write(self.0, uri, &talk_logic::rows::base64_of(bytes))
    }
    fn send_mms(&self, pdu: &[u8], id: &str) -> bool {
        texting::send_mms(self.0, &talk_logic::rows::base64_of(pdu), -1, id)
    }
    fn thread_for(&self, numbers: &[String]) -> Option<i64> {
        texting::thread(self.0, numbers)
    }
    fn share_file(&self, name: &str, mime: &str, bytes: &[u8]) -> bool {
        let Some(path) = plenty_shell::files::shared_file(self.0, name) else {
            return false;
        };
        std::fs::write(&path, bytes).is_ok()
            && plenty_shell::files::share_file(self.0, &path, mime, name).is_ok()
    }
}

/// The Talk family's events (handover §8.3): every answer is plain Rust from `talk-logic`.
fn telecom_hook(e: &Event, p: &ShellPhone) -> Option<String> {
    let f = flavour(p);
    let cc = calling_code(p);
    let list = talk::scam::List::default();
    match e.kind.as_str() {
        "calls" if f.calls() => {
            let k = kept(p);
            let now = telecom::CallsNow::parse(&e.json);
            let ringing = now.calls.iter().find(|c| c.state == "ringing");
            let warning = ringing
                .map(|c| {
                    let known = name_of(p, &c.number).is_some();
                    answers::verdict_words(&answers::scam_verdict(&k, &list, &cc, &c.number, known))
                })
                .unwrap_or_default();
            let names = |n: &str| name_of(p, n);
            Some(answers::calls(f, &k, &now, &names, &warning).to_json())
        }
        "screen" if f.calls() => {
            let k = kept(p);
            let s: Screen = telecom::parse(&e.json);
            let known = name_of(p, &s.number).is_some();
            let v = answers::scam_verdict(&k, &list, &cc, &s.number, known);
            Some(answers::screen(&k, &s.number, s.hidden, known, &v).to_json())
        }
        "call_button" => {
            let v: serde_json::Value = serde_json::from_str(&e.json).unwrap_or_default();
            match v.get("action").and_then(|a| a.as_str()).unwrap_or("") {
                "mute" => {
                    let n = telecom::calls(p);
                    telecom::mute(p, !n.muted);
                }
                "speaker" => {
                    let n = telecom::calls(p);
                    telecom::route(
                        p,
                        if n.route == "speaker" {
                            "earpiece"
                        } else {
                            "speaker"
                        },
                    );
                }
                other => {
                    telecom::act(p, "", other, "");
                }
            }
            Some("{}".into())
        }
        "sms" if f.texting() => {
            let k = kept(p);
            let t: SmsIn = telecom::parse(&e.json);
            let name = name_of(p, &t.address);
            let a = answers::text_in(&k, &t, name.is_some(), false, &list, &cc);
            if a.keep
                && rows::insert(
                    p,
                    texting::address::SMS_INBOX,
                    &talk_logic::rows::inbox_values(&t),
                )
                .is_none()
            {
                p.log("texts: one couldn't be kept");
            }
            if a.notify {
                let channel = "fossify_messages";
                let _ = plenty_shell::notify::channel(p, channel, &w("talk_messages"), true);
                let mut title = name.unwrap_or_else(|| talk::numbers::format_au(&t.address));
                let warning = answers::verdict_words(&a.verdict);
                if !warning.is_empty() {
                    title = format!("{title} · {warning}");
                }
                let id = (talk::colour::java_hash(&t.address) & 0x3fff_ffff) | 1;
                let _ = plenty_shell::notify::show(
                    p,
                    &plenty_shell::notify::Note {
                        id,
                        channel: channel.into(),
                        title,
                        text: t.body.clone(),
                        actions: Vec::new(),
                    },
                );
            }
            None
        }
        "respond" if f.texting() => {
            let v: serde_json::Value = serde_json::from_str(&e.json).unwrap_or_default();
            let number = v.get("number").and_then(|x| x.as_str()).unwrap_or("");
            let text = v.get("text").and_then(|x| x.as_str()).unwrap_or("");
            if !number.is_empty() && !text.trim().is_empty() {
                send(p, number, text);
            }
            None
        }
        "sms_sent" => {
            let s: Sent = telecom::parse(&e.json);
            if s.last && s.id.starts_with("content://") {
                let mut v = Map::new();
                v.insert(
                    "type".into(),
                    json!(if s.ok {
                        texting::sms_box::SENT
                    } else {
                        texting::sms_box::FAILED
                    }),
                );
                let _ = rows::update(p, &s.id, &v, "", &[]);
            }
            None
        }
        "sms_delivered" => {
            let s: Sent = telecom::parse(&e.json);
            if s.id.starts_with("content://") {
                let mut v = Map::new();
                v.insert("status".into(), json!(if s.ok { 0 } else { 64 }));
                let _ = rows::update(p, &s.id, &v, "", &[]);
            }
            None
        }
        "wap" if f.texting() => {
            let v: serde_json::Value = serde_json::from_str(&e.json).unwrap_or_default();
            let sub = v.get("sub").and_then(|x| x.as_i64()).unwrap_or(-1);
            let pdu = v
                .get("pdu")
                .and_then(|x| x.as_str())
                .and_then(talk_logic::rows::unbase64)
                .and_then(|b| talk::mms::read(&b));
            if let Some(n) = pdu.filter(|n| n.message_type == talk::mms::kind::NOTIFICATION_IND) {
                if n.location.is_empty()
                    || !texting::download_mms(p, &n.location, sub, &n.transaction)
                {
                    p.log("mms: a notice couldn't be fetched");
                }
            }
            None
        }
        "mms_downloaded" if f.texting() => {
            let v: serde_json::Value = serde_json::from_str(&e.json).unwrap_or_default();
            let sub = v.get("sub").and_then(|x| x.as_i64()).unwrap_or(-1);
            let got = v
                .get("pdu")
                .and_then(|x| x.as_str())
                .and_then(talk_logic::rows::unbase64)
                .and_then(|b| talk::mms::read(&b));
            if let Some(m) = got.filter(|m| m.message_type == talk::mms::kind::RETRIEVE_CONF) {
                keep_mms_in(p, &m);
                // "got it" to the carrier
                let ack = talk::mms::notify_resp(&m.transaction);
                let _ = texting::send_mms(p, &talk_logic::rows::base64_of(&ack), sub, "ack");
            } else {
                p.log("mms: a picture message couldn't be fetched");
            }
            None
        }
        "mms_sent" => {
            let s: Sent = telecom::parse(&e.json);
            if s.id.starts_with("content://mms") {
                let mut v = Map::new();
                v.insert("msg_box".into(), json!(if s.ok { 2 } else { 5 }));
                let _ = rows::update(p, &s.id, &v, "", &[]);
            }
            None
        }
        "home" => {
            // a Kotlin 0.20.4 family member asking for the private contacts (Declan's answer, 16 December 2026)
            let (method, arg) = telecom::home(&e.json);
            let mut k = kept(p);
            let answer = talk_logic::family::answer(&mut k, &method, arg.as_deref(), now());
            p.log(&format!(
                "family: {}",
                method.split(':').next().unwrap_or("")
            ));
            Some(answer.unwrap_or_default())
        }
        "missed_calls" if f.calls() => {
            let v: serde_json::Value = serde_json::from_str(&e.json).unwrap_or_default();
            let count = v.get("count").and_then(|x| x.as_i64()).unwrap_or(0);
            let number = v.get("number").and_then(|x| x.as_str()).unwrap_or("");
            let name = name_of(p, number);
            match answers::missed(count, number, name.as_deref()) {
                None => {
                    let _ = plenty_shell::notify::cancel(p, answers::MISSED_NOTE);
                }
                Some((title, text, actions)) => {
                    let channel = "missed_calls";
                    let _ = plenty_shell::notify::channel(
                        p,
                        channel,
                        &w("talk_missed_calls_channel"),
                        true,
                    );
                    let _ = plenty_shell::notify::show_notice(
                        p,
                        &plenty_shell::notify::Notice {
                            id: answers::MISSED_NOTE,
                            channel: channel.into(),
                            title,
                            text,
                            actions,
                            open: "calls".into(),
                            ..plenty_shell::notify::Notice::default()
                        },
                    );
                }
            }
            None
        }
        "role" => {
            p.log("roles: answered");
            None
        }
        // picture messages and the family's private contacts for Kotlin members: held for part A's next build
        _ => {
            p.log(&format!("telecom: {} not handled yet", e.kind));
            None
        }
    }
}

/// Keeps a fetched picture message in Android's store (the inbox) and shows it.
fn keep_mms_in(p: &ShellPhone, m: &talk::mms::Pdu) {
    let from = m.from.clone();
    let Some(thread) = texting::thread(p, std::slice::from_ref(&from)) else {
        p.log("mms: no conversation for it");
        return;
    };
    let at = if m.date > 0 { m.date * 1000 } else { now() };
    let Some(row) = rows::insert(
        p,
        texting::address::MMS,
        &talk_logic::rows::mms_values(thread, at, 1, false, &m.transaction),
    ) else {
        p.log("mms: it couldn't be kept");
        return;
    };
    let _ = rows::insert(
        p,
        &format!("{row}/addr"),
        &talk_logic::rows::mms_addr_values(&from, true),
    );
    for (i, part) in m.parts.iter().enumerate() {
        if part.content_type == "application/smil" {
            continue;
        }
        if let Some(at) = rows::insert(
            p,
            &format!("{row}/part"),
            &talk_logic::rows::mms_part_values(part, i),
        ) {
            if part.text().is_none() {
                let _ = rows::write(p, &at, &talk_logic::rows::base64_of(&part.data));
            }
        }
    }
    let channel = "fossify_messages";
    let _ = plenty_shell::notify::channel(p, channel, &w("talk_messages"), true);
    let title = name_of(p, &from).unwrap_or_else(|| talk::numbers::format_au(&from));
    let words: Vec<String> = m.parts.iter().filter_map(|x| x.text()).collect();
    let text = if words.is_empty() {
        w("talk_picture")
    } else {
        words.join(" ")
    };
    let id = (talk::colour::java_hash(&from) & 0x3fff_ffff) | 1;
    let _ = plenty_shell::notify::show(
        p,
        &plenty_shell::notify::Note {
            id,
            channel: channel.into(),
            title,
            text,
            actions: Vec::new(),
        },
    );
}

fn background_hook(_job: &str, _p: &ShellPhone) -> bool {
    true
}

fn door_hook(_p: &ShellPhone) -> Option<Box<dyn plenty_shell::family::Door + '_>> {
    None
}

/// A notification's button: the missed-call notification's Call back and Text.
fn notification_hook(action: &str, note: i32, p: &ShellPhone) {
    if let Some(n) = action.strip_prefix("callback:") {
        let _ = plenty_shell::notify::cancel(p, note);
        telecom::missed_seen(p);
        if !telecom::place_call(p, &talk::numbers::dialable(n), "") {
            p.log("missed: the call couldn't be placed");
        }
    } else if let Some(n) = action.strip_prefix("text:") {
        let _ = plenty_shell::notify::cancel(p, note);
        telecom::missed_seen(p);
        // this app when it texts (Talk), else the phone's texting app (Phone)
        let _ = plenty_shell::files::open_link(p, &format!("smsto:{}", talk::numbers::dialable(n)));
    }
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    if slint::android::init(app).is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    let opened = plenty_shell::widget::opened_at(phone, &[]);
    if let Ok(win) = TalkWindow::new() {
        crate::run(&win, Rc::new(Android(phone)), opened);
        let _ = slint::ComponentHandle::run(&win);
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    telecom: telecom_hook,
}
