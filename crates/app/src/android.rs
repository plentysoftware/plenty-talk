//! On Android: the app's start, the shell's hooks (the Talk family's `telecom` events: calls, screening, texts
//! arriving, quick replies, roles; notification buttons; background work) and the phone's side of
//! [`crate::AppPhone`], all through Plenty Core's shell. Nothing personal is logged.

use std::path::PathBuf;
use std::rc::Rc;

use plenty_shell::conversation::{Line, Message, Person};
use plenty_shell::phone::Phone as ShellPhone;
use plenty_shell::rows::{self, Query};
use plenty_shell::telecom::{
    self, CallsNow, Delivered, Delivery, Event, Role, Screen, Sent, SmsIn,
};
use plenty_shell::texting::{self, Outgoing};
use plenty_sync::calendar_bridge::Zone as _;
use serde_json::{json, Map};
use talk::flavour::Flavour;
use talk_logic::family_extras::FamilyStore;
use talk_logic::kept::Kept;
use talk_logic::{answers, fill, w};

use crate::{AppPhone, TalkWindow};

/// The shell's phone, as the screens ask of it.
struct Android(&'static ShellPhone);

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn talk_dir(p: &ShellPhone) -> std::path::PathBuf {
    p.files().unwrap_or_else(std::env::temp_dir).join("talk")
}

fn kept(p: &ShellPhone) -> Kept {
    ensure_data_key(p);
    Kept::load(&talk_dir(p))
}

/// Lock the data on this phone (Plenty Core 0.35.0, C4; 0.25.3): the data key for every store of Talk's opened from
/// now on, once the lock is on or anything is sealed, before anything is read. Without it, a store with sealed
/// things in it is locked out, and the scan and the round leave it alone.
fn ensure_data_key(p: &ShellPhone) {
    use std::sync::atomic::{AtomicBool, Ordering};
    // the lock was off and nothing sealed when last looked: turning it on sets the key itself
    static NOT_NEEDED: AtomicBool = AtomicBool::new(false);
    if talk_logic::kept::data_key().is_some() || NOT_NEEDED.load(Ordering::Relaxed) {
        return;
    }
    let k = Kept::load(&talk_dir(p));
    let joined = client(p).is_some_and(|c| c.is_joined());
    if !talk_logic::pages::data_lock_on(&k, joined) && !k.locked_out() {
        NOT_NEEDED.store(true, Ordering::Relaxed);
        return;
    }
    match plenty_shell::secret::data_key(p) {
        Ok(key) => talk_logic::kept::use_data_key(Some(key)),
        Err(e) => p.log(&format!("data lock: the key didn't open: {e}")),
    }
}

/// Seals Talk's store when Lock the data on this phone is on, or opens it back to plain when it's off (Plenty Core's
/// `apply_data_lock`, a step at a time, so stopping part-way loses nothing). Every long-lived store gets the key
/// first; it's forgotten only once everything is plain again. Off the screen's thread.
fn apply_data_lock(p: &'static ShellPhone) {
    let joined = client(p).is_some_and(|c| c.is_joined());
    let k = kept(p);
    let on = talk_logic::pages::data_lock_on(&k, joined);
    let Some(store) = k.store.as_ref() else {
        return;
    };
    if on {
        match plenty_shell::secret::data_key(p) {
            Ok(key) => {
                talk_logic::kept::use_data_key(Some(key.clone()));
                if let Some(app) = talk_sync(p) {
                    app.use_data_key(Some(key));
                }
                // the screen's own store reads what's sealed from now on
                let _ = slint::invoke_from_event_loop(|| {
                    crate::more::with_app(|_w, _p, u| {
                        if let Some(st) = &u.k.store {
                            let _ = st.set_data_key(talk_logic::kept::data_key());
                        }
                    });
                });
            }
            Err(e) => {
                p.log(&format!(
                    "data lock: the key didn't open, nothing sealed: {e}"
                ));
                return;
            }
        }
    }
    match plenty_shell::secret::apply_data_lock(p, store, on) {
        Ok(n) => {
            p.log(&format!(
                "data lock: {}, {n} changed",
                if on { "on" } else { "off" }
            ));
            if !on {
                talk_logic::kept::use_data_key(None);
                if let Some(app) = talk_sync(p) {
                    app.use_data_key(None);
                }
            }
            let _ = slint::invoke_from_event_loop(move || {
                crate::more::with_app(|_w, _p, u| {
                    if let Some(st) = &u.k.store {
                        let _ = st.set_data_key(talk_logic::kept::data_key());
                    }
                });
            });
        }
        Err(e) => p.log(&format!("data lock: stopped part-way, nothing lost: {e}")),
    }
}

/// The SIM's own emergency numbers, beside the ones known everywhere (TALK-08): Android's list for this SIM and
/// country, read by Plenty Core 0.35.0 (`telecom::emergency_numbers`, with 000, 112 and 911 always in it).
fn sim_emergency(p: &ShellPhone) -> Vec<String> {
    telecom::emergency_numbers(p)
}

fn flavour(p: &ShellPhone) -> Flavour {
    Flavour::from_package(&plenty_shell::phone::package(p).unwrap_or_default())
}

/// The Favourites widget (T29, 0.25.6): the favourites read fresh each time Android draws it (none without the
/// contacts permission, and the widget says so). A tap opens the app at `fav:<lookup>`.
fn widget_hook(
    _widget: i32,
    _tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    let rows =
        plenty_shell::rows::query(p, &talk_logic::widget::favourites_query()).unwrap_or_default();
    let (bar, accent) = flavour(p).colours();
    Some(talk_logic::widget::view(
        &talk_logic::widget::favourites(&rows),
        bar,
        accent,
        &talk_logic::widget::look_of(&kept(p)),
    ))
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

/// The contact a number belongs to, as a notice's person (their name, lookup address, number and whether they're
/// starred): one `phone_lookup` query, as Android matches numbers (Fossify reference, rule 10). `None` when it's no
/// contact's.
fn contact_of(p: &ShellPhone, number: &str) -> Option<Person> {
    let n = talk::numbers::dialable(number);
    if n.is_empty() {
        return None;
    }
    let found = rows::query(p, &talk_logic::rows::phone_lookup_query(&n))?;
    talk_logic::rows::person_from_lookup(&found, number)
}

/// A contact's name for a number (Android's own phone lookup), if it's a contact.
fn name_of(p: &ShellPhone, number: &str) -> Option<String> {
    contact_of(p, number).map(|c| c.name)
}

/// Reads rows; a failed read logs why (Plenty Core 0.34.5's `query_why`: the failure's kind and Android's words,
/// digits hidden), with only the store's place, never a number from the address.
fn query_logged(p: &ShellPhone, q: &Query) -> Option<Vec<rows::Row>> {
    match rows::query_why(p, q) {
        Ok(found) => Some(found),
        Err(why) => {
            let place: String = q
                .uri
                .split('/')
                .take(4)
                .collect::<Vec<_>>()
                .join("/")
                .chars()
                .filter(|c| !c.is_ascii_digit())
                .collect();
            p.log(&format!("rows: {place} couldn't be read: {why}"));
            None
        }
    }
}

/// The person a notice is about: the contact, else the number as Talk writes numbers.
fn person_for(contact: Option<Person>, number: &str) -> Person {
    contact.unwrap_or_else(|| Person {
        name: talk::numbers::format_au(number),
        number: number.to_string(),
        ..Person::default()
    })
}

/// The conversation's shortcut, one per thread (by the number when the thread isn't known).
fn text_shortcut(thread: Option<i64>, address: &str) -> String {
    match thread {
        Some(t) if t > 0 => format!("thread:{t}"),
        _ => format!("text:{}", talk::numbers::dialable(address)),
    }
}

/// The call the call screen was last about, to bring the screen back for the call left when it ends.
static LAST_MAIN: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// The SIM a text to `to` goes from (C-T2): its conversation's "SIM for texts", else the phone's choice (-1).
fn text_sub(p: &ShellPhone, k: &Kept, to: &str) -> i64 {
    let Some(id) = talk_logic::texting::text_sim(k, to) else {
        return -1;
    };
    telecom::sims(p)
        .into_iter()
        .find(|s| s.id == id)
        .map_or(-1, |s| s.sub)
}

fn send(p: &ShellPhone, to: &str, body: &str) -> bool {
    let thread = texting::thread(p, &[to.to_string()]).unwrap_or(0);
    let k = kept(p);
    let sub = text_sub(p, &k, to);
    let values = talk_logic::rows::outbox_values(to, body, now(), sub, thread);
    let id = rows::insert(p, "content://sms/outbox", &values).unwrap_or_default();
    texting::send(
        p,
        &Outgoing {
            address: to.into(),
            body: body.into(),
            sub,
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
        query_logged(self.0, q)
    }
    fn call_log(&self, max: i32) -> String {
        telecom::call_log(self.0, max)
    }
    fn read_lists_later(
        &self,
        want: crate::Want,
        before: Option<crate::Fresh>,
        done: Box<dyn FnOnce(crate::ListRows) + Send>,
    ) {
        let p: &'static ShellPhone = self.0;
        // Android's stores are read on a thread of their own, never the screen's (TF-01 to TF-03)
        std::thread::spawn(move || {
            done(crate::read_rows(
                &|q: &Query| query_logged(p, q),
                &|max: i32| telecom::call_log(p, max),
                want,
                before.as_ref(),
            ));
        });
    }
    fn calls_now(&self) -> CallsNow {
        telecom::calls(self.0)
    }
    fn place_call(&self, number: &str) -> bool {
        telecom::place_call(self.0, number, "")
    }
    fn act(&self, id: &str, what: &str, key: &str) -> bool {
        // Silence: the ringing stops, the call stays (Telecom's silenceRinger, the default phone app's)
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
    fn roles_changed(&self) -> bool {
        telecom::roles_changed(self.0)
    }
    fn step_back(&self) {
        plenty_shell::widget::done_setting_up(self.0);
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
    fn hand_to(&self, prefer: &[&str], uri: &str) {
        let title = w("plenty_core_open_with");
        let view = "android.intent.action.VIEW";
        let handed = plenty_shell::apps::hand_to(self.0, prefer, view, uri, "", &title);
        if handed == plenty_shell::apps::Handed::Nothing {
            self.0.log("hand to: nothing could open it");
        }
    }
    fn ask(&self, permissions: &[&str]) {
        let _ = plenty_shell::permission::ask(self.0, permissions);
    }
    fn voicemail(&self) -> String {
        telecom::voicemail_number(self.0)
    }
    fn over_lock(&self, on: bool) {
        OVER_LOCK.store(on, std::sync::atomic::Ordering::SeqCst);
        let _ = plenty_shell::screen::over_lock(self.0, on);
    }
    fn call_screen_shown(&self, shown: bool) {
        plenty_shell::telecom::call_screen_shown(self.0, shown);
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
    fn pick_photos(&self, max: usize, then: Box<dyn FnOnce(Vec<Vec<u8>>) + Send>) {
        let p: &'static ShellPhone = self.0;
        let most = u32::try_from(max.max(2)).unwrap_or(2);
        let _ =
            plenty_shell::files::pick(p, &plenty_shell::files::Pick::Images(most), move |got| {
                let pictures = plenty_shell::files::many(got.as_deref())
                    .into_iter()
                    .filter_map(|address| plenty_shell::files::read(p, &address).ok())
                    .filter(|b| b.len() < 64 * 1024 * 1024)
                    .collect();
                then(pictures);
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
        // an emergency number can never be blocked (TALK-08), whichever screen asks
        if on && talk_logic::emergency::is_emergency(number, &sim_emergency(self.0)) {
            self.0.log("block: an emergency number was refused");
            return false;
        }
        telecom::block(self.0, number, on)
    }
    fn emergency_numbers(&self) -> Vec<String> {
        sim_emergency(self.0)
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
    fn take_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        // the phone's own camera app; the photo is taken into the shell's cache, read, then let go
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Photo, move |got| {
            let bytes = got.and_then(|path| {
                let b = std::fs::read(&path).ok();
                let _ = std::fs::remove_file(&path);
                b
            });
            then(bytes.filter(|b| !b.is_empty() && b.len() < 64 * 1024 * 1024));
        });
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
    fn shared_page(&self, id: &str) -> Option<plenty_ui::settings::Page> {
        sync_page(self.0, id).or_else(|| crate::backups::page(self.0, id))
    }
    fn shared_choice(&self, key: &str, value: &plenty_ui::settings::Value) -> bool {
        crate::backups::choose(self.0, key, value)
    }
    fn sync_lock(&self) -> String {
        sync_keep(self.0).map_or_else(|| "backup".into(), |k| k.lock().name().to_string())
    }
    fn has_backup_password(&self) -> bool {
        plenty_shell::secret::backup_password(self.0).is_some()
    }
    fn set_sync_lock(
        &self,
        lock: &str,
        password: Option<String>,
        done: Box<dyn FnOnce(String) + Send>,
    ) {
        use plenty_sync::phone::keep::Lock;
        let p: &'static ShellPhone = self.0;
        let lock = Lock::from_name(lock);
        // the password is sealed by the phone's keystore: never on the screen's thread
        std::thread::spawn(move || {
            let Some(keep) = sync_keep(p) else {
                done(String::new());
                return;
            };
            keep.set_lock(lock);
            let said = match (lock, password) {
                (Lock::Own, Some(pw)) => keep
                    .set_folder_password(Some(&pw))
                    .err()
                    .unwrap_or_default(),
                _ => String::new(),
            };
            done(said);
        });
    }
    fn backup_password(
        &self,
        what: &str,
        password: Option<String>,
        done: Box<dyn FnOnce(String) + Send>,
    ) {
        let p: &'static ShellPhone = self.0;
        let what = what.to_string();
        // the password's key is made slowly on purpose: never on the screen's thread
        std::thread::spawn(move || {
            done(crate::backups::password(p, &what, password.as_deref()));
        });
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(w("plenty_sync_no_wifi")));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let app = flavour(p).id();
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let r = match scanned {
                Some(text) => pair_scan(&keep, app, &name, &wifi, &text, &ask, &now),
                None => pair_show(
                    &keep,
                    app,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            if r.is_ok() {
                // syncing with the paired device from now on, as folder sync does
                use plenty_shell::background::{schedule, When};
                let _ = schedule(p, talk_logic::sync::OTHER_JOB, When::Every(15), true);
                let _ = schedule(p, talk_logic::sync::OTHER_JOB, When::Once(1), true);
            }
            then(
                r.map(|n| {
                    if n.is_empty() {
                        w("plenty_sync_phone")
                    } else {
                        n
                    }
                })
                .map_err(|e| match e {
                    PairProblem::NoWifi => w("plenty_sync_no_wifi"),
                    PairProblem::NotACode => w("plenty_sync_not_a_code"),
                    PairProblem::OtherApp(a) => fill("plenty_sync_other_app", &[&a]),
                    PairProblem::CantConnect => w("plenty_sync_cant_connect"),
                    PairProblem::Itself => w("plenty_sync_itself"),
                    PairProblem::Stopped => String::new(),
                    PairProblem::NotPaired => w("plenty_sync_not_paired"),
                }),
            );
        });
    }
    fn can_transcribe(&self) -> bool {
        let cpu = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        talk_logic::speech::phone_can(std::env::consts::ARCH, &cpu)
    }
    fn has_words_model(&self) -> bool {
        self.0
            .files()
            .is_some_and(|f| talk_logic::speech::has_model(&f))
    }
    fn fetch_words_model(&self, then: Box<dyn FnOnce(Result<(), String>) + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let Some(files) = p.files() else {
                then(Err(w("talk_words_download_failed")));
                return;
            };
            let free = plenty_shell::media::free_space(p).unwrap_or(u64::MAX);
            let http = plenty_sync::http::UreqHttp::new();
            let stop = std::sync::atomic::AtomicBool::new(false);
            then(talk_logic::speech::download(
                &http,
                &files,
                free,
                &stop,
                &mut |_| {},
            ));
        });
    }
    fn words_of(&self, uri: &str, then: Box<dyn FnOnce(Result<String, String>) + Send>) {
        let p: &'static ShellPhone = self.0;
        let uri = uri.to_string();
        std::thread::spawn(move || then(voicemail_words(p, &uri)));
    }
    fn voice_read(&self, part: i64, then: crate::VoiceRead) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            then(voice_sound(p, part).map(|(pcm, rate, ch)| {
                (
                    talk_logic::voice::bars(&pcm, ch, talk_logic::voice::BARS),
                    talk_logic::voice::length_ms(pcm.len(), rate, ch),
                )
            }));
        });
    }
    fn voice_play(&self, part: i64, from_ms: i64, tick: Box<dyn Fn(i64, bool) + Send>) -> bool {
        let p: &'static ShellPhone = self.0;
        let turn = VOICE_TURN.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        std::thread::spawn(move || voice_out(p, part, from_ms, turn, &*tick));
        true
    }
    fn open_bytes(&self, name: &str, mime: &str, bytes: &[u8]) -> bool {
        let Some(path) = plenty_shell::files::shared_file(self.0, name) else {
            return false;
        };
        std::fs::write(&path, bytes).is_ok()
            && plenty_shell::files::open_file(self.0, &path, mime).is_ok()
    }
    fn rec_start(&self) -> bool {
        if let Ok(mut b) = RECORDED.lock() {
            b.clear();
        }
        let most = talk_logic::voice::record_most_samples();
        let spec = plenty_shell::audio::MicSpec {
            rate: talk_logic::voice::RECORD_RATE,
            channels: 1,
            device: 0,
            call: false,
            noise: true,
            agc: true,
        };
        let started = plenty_shell::audio::start_mic(self.0, spec, move |pcm| {
            if let Ok(mut b) = RECORDED.lock() {
                if b.len() < most {
                    b.extend_from_slice(pcm);
                }
            }
        });
        if let Err(e) = &started {
            self.0.log(&format!("voice message: {e}"));
        }
        started.is_ok()
    }
    fn rec_stop(&self, keep: bool, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let _ = plenty_shell::audio::stop_mic(self.0);
        let pcm = RECORDED
            .lock()
            .map(|mut b| std::mem::take(&mut *b))
            .unwrap_or_default();
        if !keep || pcm.is_empty() {
            then(None);
            return;
        }
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let made = p.files().and_then(|f| {
                let path = f.join("voice-message.3gp");
                let made = talk_logic::voice::encode(&path, &pcm);
                let _ = std::fs::remove_file(&path);
                if let Err(e) = &made {
                    p.log(&format!("voice message: {e}"));
                }
                made.ok()
            });
            then(made);
        });
    }
    fn voice_stop(&self) {
        VOICE_TURN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
    fn join_preview(
        &self,
        link: &plenty_sync::link::JoinLink,
        then: Box<dyn FnOnce(Option<String>, Option<String>) + Send>,
    ) {
        let p: &'static ShellPhone = self.0;
        let link = link.clone();
        std::thread::spawn(move || {
            let preview = client(p).and_then(|c| c.preview(&link).ok().flatten());
            match preview {
                Some(v) => then(Some(v.house), v.person),
                None => then(None, None),
            }
        });
    }
    fn join(
        &self,
        link: plenty_sync::link::JoinLink,
        name: Option<String>,
        then: crate::JoinAnswer,
    ) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            // the first round ran in the join: what it brought that the phone doesn't allow yet, said at once
            then(join_with(p, &link, name.as_deref()).map(|house| {
                let waiting = talk_logic::sync::waiting_words_for(
                    talk_logic::sync::waiting(&kept(p)),
                    flavour(p).name(),
                    allowed(p)[0],
                );
                (house, waiting)
            }))
        });
    }
    fn join_host(
        &self,
        app: &str,
        syncs: Vec<String>,
        home: Box<dyn Fn()>,
        connect_page: Box<dyn Fn()>,
    ) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        let p: &'static ShellPhone = self.0;
        let sync = sync_app(p)?;
        Some(Rc::new(
            plenty_shell::join::ShellJoin::new(p, app, sync)
                .with_syncs(syncs)
                .then_home(home)
                .connect_page(connect_page),
        ))
    }
    fn feedback_details(&self) -> String {
        let a = plenty_shell::crash::about(self.0);
        let details = plenty_ui::feedback::details(
            &a.name,
            Some(&a.version),
            None,
            &a.android,
            a.api,
            &a.maker,
            &a.model,
        );
        // the texts' own log: codes, SIM and reasons, never a number or words (0.25.0)
        let path = self.0.files().map(|d| d.join(talk_logic::sent::LOG_FILE));
        let log = path.and_then(|p| std::fs::read_to_string(p).ok());
        match log.filter(|l| !l.trim().is_empty()) {
            Some(l) => format!("{details}\n\n{}\n{l}", w("talk_texts_log")),
            None => details,
        }
    }
    fn lock_screen(&self, choice: &str) {
        lock_words(self.0, choice);
    }
    fn scan_code(&self, prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn delete_calls(&self, ids: &[String]) -> bool {
        telecom::delete_calls(self.0, ids) >= 0
    }
    fn work_later(&self, job: crate::Job) -> Option<crate::Job> {
        let p: &'static ShellPhone = self.0;
        // a thread of its own with a store of its own, as a backup's (0.24.8: thousands deleted at once)
        std::thread::spawn(move || job(&Android(p), &kept(p)));
        None
    }
    fn anywhere(&self) -> Option<crate::Anywhere> {
        let p: &'static ShellPhone = self.0;
        Some(Box::new(move |f: &mut dyn FnMut(&dyn AppPhone, &Kept)| {
            f(&Android(p), &kept(p))
        }))
    }
    fn delete_rows(&self, uri: &str, filter: &str, args: &[&str]) -> bool {
        rows::delete(self.0, uri, filter, args).is_some()
    }
    fn fetch_voicemail(&self, uri: &str) -> bool {
        telecom::fetch_voicemail(self.0, uri)
    }
    fn new_opening(&self) -> Option<Option<String>> {
        plenty_shell::widget::took_new_intent(self.0).then(|| opening(self.0))
    }
    fn conversation_unread(&self, thread: i64) {
        let th = thread.to_string();
        let mut v = Map::new();
        v.insert("read".into(), json!(0));
        let _ = rows::update(
            self.0,
            "content://sms",
            &v,
            "_id = (SELECT MAX(_id) FROM sms WHERE thread_id = ? AND type = 1)",
            &[&th],
        );
    }
    fn conversation_read(&self, address: &str) {
        mark_read(self.0, address);
        let _ = plenty_shell::notify::cancel(self.0, text_note(address));
    }
    fn joined(&self) -> bool {
        client(self.0).is_some_and(|c| c.is_joined())
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn everything(&self) -> Option<(String, Vec<u8>)> {
        crate::backups::everything(self.0).ok()
    }
    fn backup_parts(&self, then: Box<dyn FnOnce(Option<talk_logic::backups::Parts>) + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || then(Some(crate::backups::parts(p, &kept(p)))));
    }
    fn export_parts(
        &self,
        parts: talk_logic::backups::Parts,
        done: Box<dyn FnOnce(String) + Send>,
    ) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || done(crate::backups::export_chosen(p, &parts)));
    }
    fn bring_in_parts(
        &self,
        parts: talk_logic::backups::Parts,
        done: Box<dyn FnOnce(String) + Send>,
    ) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || done(crate::backups::bring_in_chosen(p, &parts)));
    }
    fn bring_in(&self, bytes: Vec<u8>, done: Box<dyn FnOnce(String) + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || done(crate::backups::bring_in_bytes(p, bytes)));
    }
    fn shared_action(&self, id: &str, row: usize, done: Box<dyn FnOnce(String) + Send>) -> bool {
        let p: &'static ShellPhone = self.0;
        if crate::backups::is_action(id) {
            crate::backups::action(p, id, done)
        } else {
            sync_action(p, id, row, done)
        }
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn watch_screenshots(&self) {
        let _ = plenty_shell::files::watch_screenshots(self.0);
    }
    fn screenshot_tried(&self) -> bool {
        plenty_shell::files::screenshot_tried(self.0)
    }
    fn screenshot_once(&self, app: &str) {
        if plenty_shell::files::screenshot_once(self.0, app).is_err() {
            self.log("screenshot: once couldn't be taken");
        }
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        let title = w("plenty_app_lock");
        let cancel = w("cancel");
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(matches!(a, plenty_shell::biometric::Answer::Yes))
        });
    }
    fn pick_date(&self, at: (i32, u32, u32), then: crate::DateThen) {
        let _ = plenty_shell::pickers::date(self.0, at, then);
    }
    fn pick_time(&self, at: (u32, u32), then: crate::TimeThen) {
        let h24 = plenty_shell::phone::uses_24_hour(self.0);
        let _ = plenty_shell::pickers::time(self.0, at, h24, then);
    }
    fn plan_texts(&self, plan: &[(String, i64)]) {
        // Android's alarms are set off the screen's thread, after the first frame; the newest plan is the one set
        static NEWEST: std::sync::Mutex<Option<Vec<(String, i64)>>> = std::sync::Mutex::new(None);
        if let Ok(mut n) = NEWEST.lock() {
            *n = Some(plan.to_vec());
        }
        let p: &'static ShellPhone = self.0;
        crate::frame::after(move || {
            let Ok(mut n) = NEWEST.lock() else {
                return;
            };
            if let Some(plan) = n.take() {
                plan_texts(p, &plan);
            }
        });
    }
    fn pick_sound(&self, ringtone: bool, current: Option<String>, then: crate::SoundThen) {
        use plenty_shell::sound::SoundKind;
        let kind = if ringtone {
            SoundKind::Ringtone
        } else {
            SoundKind::Notification
        };
        let _ = plenty_shell::sound::pick_sound(self.0, kind, current.as_deref(), then);
    }
    fn sound_title(&self, uri: &str) -> Option<String> {
        plenty_shell::sound::title(self.0, uri)
    }
    fn sims(&self) -> Vec<(String, String)> {
        telecom::sims(self.0)
            .into_iter()
            .map(|s| (s.id, s.label))
            .collect()
    }
    fn place_call_on(&self, number: &str, sim: &str) -> bool {
        telecom::place_call(self.0, number, sim)
    }
    fn full_screen_allowed(&self) -> bool {
        telecom::full_screen_allowed(self.0)
    }
    fn open_full_screen_page(&self) {
        if telecom::open_full_screen_page(self.0).is_err() {
            self.0
                .log("settings: Android's full-screen page couldn't be opened");
        }
    }
    fn fetch_mms(&self, location: &str, transaction: &str) -> bool {
        // the SIM it came to, from its notice (0.25.0: the tap asked the phone's default, -1)
        let sub = mms_notice_sub(self.0, transaction);
        let started = texting::download_mms(self.0, location, sub, transaction);
        let line = format!("mms: download asked, SIM {sub}, started {started}");
        texts_log(self.0, &line);
        started
    }
    fn resend_text(&self, id: i64, to: &str, body: &str) -> bool {
        let row = format!("content://sms/{id}");
        let mut v = Map::new();
        v.insert("type".into(), json!(texting::sms_box::OUTBOX));
        let _ = rows::update(self.0, &row, &v, "", &[]);
        let _ = plenty_shell::notify::cancel(self.0, not_sent_note(to));
        let k = kept(self.0);
        let sent = texting::send(
            self.0,
            &Outgoing {
                address: to.into(),
                body: body.into(),
                sub: text_sub(self.0, &k, to),
                id: row,
                delivery: k.on("enable_delivery_reports"),
            },
        );
        let line = format!("texts: one sent again, handed on {sent}");
        texts_log(self.0, &line);
        sent
    }
    fn has_app(&self, package: &str) -> bool {
        plenty_shell::family::app_label(self.0, package).is_some()
    }
    fn open_app(&self, package: &str) {
        let _ = plenty_shell::family::open_app(self.0, package);
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn has_permission(&self, permission: &str) -> bool {
        plenty_shell::permission::has(self.0, permission)
    }
    fn lookup_names(&self, numbers: Vec<String>, done: crate::NamesThen) {
        let p: &'static ShellPhone = self.0;
        // on its own thread, once the first frame is up
        crate::frame::after(move || {
            let found = numbers
                .into_iter()
                .map(|n| {
                    let name = rows::query(p, &talk_logic::rows::phone_lookup_query(&n))
                        .and_then(|r| talk_logic::rows::name_from_lookup(&r));
                    (n, name)
                })
                .collect();
            done(found);
        });
    }
    fn write_waiting(&self, done: Box<dyn FnOnce(usize) + Send>) {
        let p: &'static ShellPhone = self.0;
        // on its own thread, once the first frame is up (at once after that)
        crate::frame::after(move || done(write_waiting(p)));
    }
    fn share_extras(&self, done: Box<dyn FnOnce(usize) + Send>) {
        let p: &'static ShellPhone = self.0;
        // on its own thread, once the first frame is up (at once after that)
        crate::frame::after(move || {
            let taken = talk_sync(p).map_or(0, |t| t.exchange_extras(false));
            done(taken);
        });
    }
    fn need_state(&self, need: plenty_shell::permission::Need) -> plenty_shell::permission::State {
        plenty_shell::permission::state(self.0, need)
    }
    fn fix_need(&self, need: plenty_shell::permission::Need, then: Box<dyn FnOnce(bool) + Send>) {
        plenty_shell::permission::fix(self.0, need, then);
    }
    fn open_or_ask_need(
        &self,
        need: plenty_shell::permission::Need,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        plenty_shell::permission::open_or_ask(self.0, need, then);
    }
    fn settle_clash(&self, keep: i32) {
        let p = self.0;
        std::thread::spawn(move || settle_clash(p, keep));
    }
    fn data_key_ready(&self) {
        ensure_data_key(self.0);
    }
    fn apply_ringing_moves(&self) {
        apply_ringing_moves(self.0);
    }
    fn apply_data_lock(&self) {
        let p = self.0;
        // turning it on: the key on the screen's own store before anything is sealed
        let joined = client(p).is_some_and(|c| c.is_joined());
        if talk_logic::pages::data_lock_on(&Kept::load(&talk_dir(p)), joined) {
            if let Ok(key) = plenty_shell::secret::data_key(p) {
                talk_logic::kept::use_data_key(Some(key));
            }
        }
        std::thread::spawn(move || apply_data_lock(p));
    }
    fn region(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_default()
    }
    fn first_day(&self) -> Option<i32> {
        plenty_shell::phone::first_day(self.0, None)
    }
    fn phone_dark(&self) -> bool {
        plenty_shell::screen::phone_dark(self.0)
    }
    fn copy_text(&self, label: &str, text: &str) {
        let _ = plenty_shell::crash::copy_details(self.0, label, text);
    }
    fn add_event(&self, title: &str, start: i64, end: i64, all_day: bool, place: &str) {
        let e = plenty_shell::calendar::NewEvent {
            title: title.to_string(),
            start,
            end,
            all_day,
            location: place.to_string(),
            notes: String::new(),
            busy: true,
        };
        if plenty_shell::calendar::add_with_chooser(self.0, &e, &w("talk_add_to_calendar")).is_err()
        {
            self.0.log("calendar: no calendar app could take the event");
        }
    }
    fn share_words(&self, title: &str, words: &str) {
        if plenty_shell::files::share_text(self.0, title, words).is_err() {
            self.0.log("share: Android couldn't share the words");
        }
    }
    fn household_send(
        &self,
        body: serde_json::Value,
        then: Box<dyn FnOnce(crate::HouseholdAnswer) + Send>,
    ) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || then(household_send(p, &body)));
    }
    fn household_refresh(&self, then: Box<dyn FnOnce() + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            household_round(p);
            then();
        });
    }
    fn household_listen(&self) {
        household_listen(self.0);
    }
    fn ok_check_answer(&self, then: Box<dyn FnOnce(bool) + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || then(ok_check_answer(p)));
    }
    fn unlocked_in_front(&self) -> bool {
        use std::sync::atomic::Ordering;
        IN_FRONT.load(Ordering::SeqCst) && !OVER_LOCK.load(Ordering::SeqCst)
    }
    fn share_file(&self, name: &str, mime: &str, bytes: &[u8]) -> bool {
        let Some(path) = plenty_shell::files::shared_file(self.0, name) else {
            return false;
        };
        std::fs::write(&path, bytes).is_ok()
            && plenty_shell::files::share_file(self.0, &path, mime, name).is_ok()
    }
    fn sdk(&self) -> i32 {
        plenty_shell::phone::sdk(self.0)
    }
    fn card_link(
        &self,
        path: String,
        photo: bool,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || {
            let got = match client(p) {
                Some(c) => c
                    .call("PUT", &path, Some(&talk_logic::my_card::link_body(photo)))
                    // a card the phone hasn't sent yet (Plenty Connect's `not-synced`): wait for the sync
                    .map_err(|e| {
                        p.log(&format!("card link: {}", e.code));
                        w(if e.code == "not-synced" {
                            "talk_card_link_not_synced"
                        } else {
                            "talk_card_link_failed"
                        })
                    })
                    .and_then(|a| {
                        talk_logic::my_card::link_of(&a).ok_or_else(|| w("talk_card_link_failed"))
                    }),
                None => Err(w("talk_card_link_failed")),
            };
            crate::people::later(move |_w, _p, _u| then(got));
        });
    }
    fn scan_ready(&self) -> bool {
        self.0
            .files()
            .is_some_and(|f| talk_logic::card_scan::has_models(&f))
    }
    fn fetch_scan_models(
        &self,
        wifi_only: bool,
        then: Box<dyn FnOnce(Result<bool, String>) + Send>,
    ) {
        let p: &'static ShellPhone = self.0;
        if wifi_only {
            // once, when the phone is on a network that isn't metered (WorkManager's UNMETERED)
            let needs = plenty_shell::background::Needs {
                wifi: true,
                ..plenty_shell::background::Needs::default()
            };
            let r = plenty_shell::background::schedule_needing(
                p,
                talk_logic::card_scan::JOB,
                plenty_shell::background::When::Once(0),
                needs,
            );
            then(
                r.map(|()| false)
                    .map_err(|_| w("talk_scan_download_failed")),
            );
            return;
        }
        std::thread::spawn(move || then(fetch_scan_models_now(p).map(|()| true)));
    }
    fn read_card(&self, then: Box<dyn FnOnce(Result<String, String>) + Send>) {
        let p: &'static ShellPhone = self.0;
        self.take_photo(Box::new(move |got| {
            let Some(bytes) = got else {
                then(Err(String::new()));
                return;
            };
            std::thread::spawn(move || then(read_card_photo(p, &bytes)));
        }));
    }
    fn plan_birthdays(&self, plan: &[talk_logic::birthdays::Upcoming]) {
        let p = self.0;
        let f = flavour(p);
        let all: Vec<plenty_shell::remind::Reminder> = plan
            .iter()
            .map(|b| {
                let mut r = plenty_shell::remind::Reminder::new(&b.id, b.at, birthday_note(&b.id));
                r.channel = BIRTHDAY_CHANNEL.into();
                r.title = b.title.clone();
                r.text = b.line.clone();
                r.open = format!("{}{}", talk_logic::reach::CONTACT, b.lookup);
                match (&b.number, b.on_day) {
                    (Some(n), true) => {
                        if f.calls() {
                            r.buttons.push(plenty_shell::remind::Button::new(
                                &format!("bday_call:{n}"),
                                &w("talk_call"),
                            ));
                        }
                        // a notice's button can't start a text app from the background: it opens the app at a
                        // new text with the greeting, ready to change
                        r.buttons.push(plenty_shell::remind::Button::opens(
                            &format!("bday_text:{n}"),
                            &w("talk_text"),
                            &format!("text:{n}\n{}", talk_logic::birthdays::greeting(b)),
                        ));
                    }
                    _ => r.buttons.push(plenty_shell::remind::Button::opens(
                        &format!("bday_card:{}", b.lookup),
                        &w("talk_bday_card"),
                        &format!("{}{}", talk_logic::reach::CONTACT, b.lookup),
                    )),
                }
                r
            })
            .collect();
        if !all.is_empty() {
            let _ =
                plenty_shell::notify::channel(p, BIRTHDAY_CHANNEL, &w("talk_bday_channel"), true);
        }
        if plenty_shell::remind::plan_kind(p, talk_logic::birthdays::PREFIX, &all).is_err() {
            p.log("birthdays: couldn't be set");
        }
    }
    fn plan_call_backs(&self, k: &Kept) {
        plan_call_backs(self.0, k);
    }
    fn refresh_widgets(&self) {
        let _ = plenty_shell::widget::refresh(self.0, talk_logic::widget::RECEIVER);
    }
    fn pin_widget(&self) -> bool {
        plenty_shell::widget::can_pin(self.0)
            && plenty_shell::widget::request_pin(self.0, talk_logic::widget::RECEIVER)
    }
    fn set_shortcuts(&self, all: &[plenty_shell::shortcut::Shortcut]) {
        if let Err(e) = plenty_shell::shortcut::set(self.0, all) {
            self.0.log(&format!("shortcuts: {e}"));
        }
    }
    fn request_tile(&self, class: &str, label: &str, then: Box<dyn FnOnce(Option<bool>) + Send>) {
        use plenty_shell::widget::TileAnswer;
        // the answer comes once; a request Android couldn't start answers None at once
        let once = std::sync::Arc::new(std::sync::Mutex::new(Some(then)));
        let later = once.clone();
        // by its class: Talk's second tile, New text, too (Plenty Core 0.35.3)
        let asked = plenty_shell::widget::request_tile_named(self.0, class, label, move |a| {
            let got = match a {
                TileAnswer::Added | TileAnswer::AlreadyAdded => Some(true),
                TileAnswer::NotAdded => Some(false),
                TileAnswer::Unsupported | TileAnswer::Failed => None,
            };
            if let Some(f) = later.lock().unwrap_or_else(|e| e.into_inner()).take() {
                f(got);
            }
        });
        if asked.is_err() {
            if let Some(f) = once.lock().unwrap_or_else(|e| e.into_inner()).take() {
                f(None);
            }
        }
    }
}

/// Whether a call about to ring must ring whatever the settings say (TALK-08): it's from an emergency number, or a
/// call to one was made in the last 24 hours. A call made from another app (the lock screen's emergency dialler) is
/// found in the call log when this app never saw it.
fn emergency_day(p: &ShellPhone, number: &str) -> bool {
    use talk_logic::emergency;
    let dir = talk_dir(p);
    let sim = sim_emergency(p);
    let t = now();
    // the app's own time, or the shell's (Plenty Core 0.35.0: kept as any call to one goes out), the later
    let mut last = emergency::last(&dir).max(telecom::last_emergency_call(p));
    if !emergency::let_ring(number, &sim, last, t) {
        if let Some(at) = emergency::newest_in_log(&telecom::call_log(p, 100), &sim) {
            let _ = emergency::called(&dir, at);
            last = Some(last.map_or(at, |l| l.max(at)));
        }
    }
    emergency::let_ring(number, &sim, last, t)
}

/// Flip to silence and pocket mode (T15, 0.25.7) told to the shell (Plenty Core 0.35.3's `ringing_moves`): flip to
/// silence waits while the 24 hours after an emergency call run, so a call back always rings.
fn apply_ringing_moves(p: &ShellPhone) {
    if !flavour(p).calls() {
        return;
    }
    let last = talk_logic::emergency::last(&talk_dir(p)).max(telecom::last_emergency_call(p));
    let day = talk_logic::emergency::quiet(last, now());
    let (face_down, pocket) = talk_logic::ringing::moves(&kept(p), day);
    telecom::ringing_moves(p, face_down, pocket);
}

/// The last call announced (T14): each call is announced once.
static ANNOUNCED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
/// The last number the call screen silenced or blocked: never announced.
static SILENCED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Announce who's calling (T14, 0.25.7, off): "Call from Ava" read once over the ringing call's ring, on the ring's
/// own stream (Plenty Core 0.35.3's `speak_over_ring`), with headphones only unless chosen always.
fn announce(p: &ShellPhone, k: &Kept, now_calls: &telecom::CallsNow, call: &telecom::LiveCall) {
    let silenced = SILENCED
        .lock()
        .is_ok_and(|s| !s.is_empty() && talk::numbers::same(s.as_str(), &call.number));
    if !talk_logic::ringing::announces(k, &now_calls.routes, silenced) {
        return;
    }
    let Ok(mut last) = ANNOUNCED.lock() else {
        return;
    };
    if *last == call.id {
        return;
    }
    last.clone_from(&call.id);
    drop(last);
    let hidden = talk::numbers::hidden(&call.number);
    let name = if hidden {
        None
    } else {
        name_of(p, &call.number)
    };
    let reading = plenty_shell::speech::Reading {
        lines: vec![talk_logic::ringing::announce_words(name.as_deref(), hidden)],
        voice: String::new(),
        speed: 1.0,
        pause_ms: 0,
        channel: String::new(),
        title: String::new(),
        stop: String::new(),
    };
    if let Err(e) = plenty_shell::speech::speak_over_ring(p, &reading) {
        p.log(&format!("announce: {e}"));
    }
}

/// The Talk family's events (handover §8.3): every answer is plain Rust from `talk-logic`.
fn telecom_hook(e: &Event, p: &ShellPhone) -> Option<String> {
    let f = flavour(p);
    let cc = calling_code(p);
    match e.kind.as_str() {
        "calls" if f.calls() => {
            let k = kept(p);
            let now = telecom::CallsNow::parse(&e.json);
            // a call to or from an emergency number starts the day in which nothing is blocked (TALK-08)
            let sim = sim_emergency(p);
            let emergency = now
                .calls
                .iter()
                .any(|c| talk_logic::emergency::is_emergency(&c.number, &sim));
            if emergency && !talk_logic::emergency::called(&talk_dir(p), self::now()) {
                p.log("emergency: the call's time couldn't be kept");
            }
            let ringing = now.calls.iter().find(|c| c.state == "ringing");
            // flip to silence waits out the emergency day from its first call (T15)
            if emergency {
                apply_ringing_moves(p);
            }
            // announce who's calling (T14), once a call
            if let Some(c) = ringing {
                announce(p, &k, &now, c);
            }
            let warning = ringing
                .map(|c| {
                    let known = name_of(p, &c.number).is_some();
                    answers::verdict_words(&answers::scam_verdict(&k, &cc, &c.number, known))
                })
                .unwrap_or_default();
            let names = |n: &str| name_of(p, n);
            let mut a = answers::calls(f, &k, &now, &names, &warning);
            let main = answers::main_call(&now);
            // the caller as the notice's person (their contact's address; "" the call's own tel:), so Do Not
            // Disturb lets a starred caller's call screen through (Plenty Core 0.34.5)
            a.person = main
                .filter(|c| !talk::numbers::hidden(&c.number))
                .and_then(|c| contact_of(p, &c.number))
                .map(|c| c.lookup)
                .unwrap_or_default();
            // the call it was about ended and another is left: the call screen comes back for it (Fossify's)
            if let Ok(mut last) = LAST_MAIN.lock() {
                if answers::reopen(&last, &now) {
                    a.open = true;
                }
                *last = main.map(|c| c.id.clone()).unwrap_or_default();
            }
            Some(a.to_json())
        }
        "screen" if f.calls() => {
            let k = kept(p);
            let s: Screen = telecom::parse(&e.json);
            let known = name_of(p, &s.number).is_some();
            let v = answers::scam_verdict(&k, &cc, &s.number, known);
            let ring = emergency_day(p, &s.number);
            let mut a = answers::screen(&k, &s.number, s.hidden, known, &v, ring);
            // "Who's calling?" text (T20, 0.25.6, off): to voicemail with the text; a second call within 5 min rings
            let can_text = flavour(p).texting() && answers::can_text_back(&s.number, &cc, &v);
            if !a.block
                && talk_logic::whos_calling::decide(&k, &s.number, known, can_text, ring, now())
            {
                a.block = true;
                let mut k = kept(p);
                talk_logic::whos_calling::note(&mut k, &s.number, now());
                let _ = k.save();
                if !send(p, &s.number, &talk_logic::whos_calling::words()) {
                    p.log("who's calling: the text couldn't be sent");
                }
            }
            // Block by prefix and country (T28, 0.25.6): never for a contact, an emergency number or the emergency day
            if !ring && !a.block {
                match talk_logic::block_rules::for_call(&k, &s.number, &cc, known) {
                    Some(talk_logic::block_rules::Act::Block) => a.block = true,
                    Some(talk_logic::block_rules::Act::Silence) => a.silence = true,
                    None => {}
                }
            }
            // a silenced or blocked call is never announced (T14)
            if let Ok(mut quiet) = SILENCED.lock() {
                *quiet = if a.block || a.silence {
                    s.number.clone()
                } else {
                    String::new()
                };
            }
            Some(a.to_json())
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
            // how long a text takes from arriving to its notification (0.24.4: notifications that came late)
            let started = std::time::Instant::now();
            let k = kept(p);
            let t: SmsIn = telecom::parse(&e.json);
            let contact = contact_of(p, &t.address);
            // a muted conversation keeps the text and stays quiet (Mute 1 to 24 hours or until unmuted)
            let thread = texting::thread(p, std::slice::from_ref(&t.address));
            let muted = thread.is_some_and(|th| {
                talk::extras::muted(&extras_text(&k, "muted"), now()).contains_key(&th)
            });
            let a = answers::text_in(&k, &t, contact.is_some(), muted, &cc);
            let row = if a.keep {
                let row = rows::insert(
                    p,
                    texting::address::SMS_INBOX,
                    &talk_logic::rows::inbox_values(&t),
                );
                if row.is_none() {
                    p.log("texts: one couldn't be kept");
                } else {
                    // Messages shows it at once: at the top, unread
                    crate::texts_changed();
                }
                row
            } else {
                None
            };
            let kept_ms = started.elapsed().as_millis();
            if a.notify {
                show_text(p, &k, &t, contact, &a, thread, row.as_deref());
            }
            p.log(&format!(
                "texts: one arrived, kept in {kept_ms} ms, shown in {} ms",
                started.elapsed().as_millis()
            ));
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
            // Android's own code, never Core's "ok" (which counted RESULT_ERROR_NONE, 0, as a failure); a long
            // text went only when every part did (0.25.0: "Not sent" for texts that arrived)
            let went = part_answer(&s.id, s.last, s.code);
            let line = format!("texts: sent answer {}, last part {}", s.code, s.last);
            texts_log(p, &line);
            if let (Some(went), true) = (went, s.id.starts_with("content://")) {
                let mut v = Map::new();
                v.insert(
                    "type".into(),
                    json!(if went {
                        texting::sms_box::SENT
                    } else {
                        texting::sms_box::FAILED
                    }),
                );
                let _ = rows::update(p, &s.id, &v, "", &[]);
                crate::texts_changed();
                crate::conversation_changed();
                // a text that didn't go is said, never silent (Fossify's "Message not sent"); one that went after
                // all takes back any "Not sent" said before
                if !went {
                    // why, in Android's own terms put plainly (Plenty Core 0.35.0); a long text whose last part
                    // went but an earlier one didn't has no code to say
                    let why = (!talk_logic::sent::sent_ok(s.code))
                        .then(|| telecom::why_not_sent(s.code, s.http, false));
                    not_sent(p, &s.id, why);
                } else if let Some(to) = text_address(p, &s.id) {
                    let _ = plenty_shell::notify::cancel(p, not_sent_note(&to));
                }
            }
            None
        }
        "sms_delivered" => {
            // what the report itself says (Plenty Core 0.34.5), not the result code, which is nearly always OK
            let d: Delivery = telecom::parse(&e.json);
            if d.id.starts_with("content://") {
                let mut v = Map::new();
                let status = match d.delivered() {
                    Delivered::Yes => texting_status::DONE,
                    Delivered::Pending => texting_status::PENDING,
                    Delivered::Failed => texting_status::FAILED,
                };
                v.insert("status".into(), json!(status));
                // it arrived: never "not sent", whatever the sent answer said
                if d.delivered() == Delivered::Yes {
                    v.insert("type".into(), json!(texting::sms_box::SENT));
                    if let Some(to) = text_address(p, &d.id) {
                        let _ = plenty_shell::notify::cancel(p, not_sent_note(&to));
                    }
                }
                let _ = rows::update(p, &d.id, &v, "", &[]);
                crate::texts_changed();
                crate::conversation_changed();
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
                // kept first, so a failed download still leaves "Tap to download" in the conversation (0.24.5)
                if !n.from.is_empty() && !n.location.is_empty() {
                    let kept = telecom::keep_mms_notice(
                        p,
                        &telecom::MmsNotice {
                            from: n.from.clone(),
                            location: n.location.clone(),
                            transaction: n.transaction.clone(),
                            size: n.size,
                            expiry: 0,
                            date_ms: now(),
                            sub,
                        },
                    );
                    if kept.is_none() {
                        p.log("mms: its notice couldn't be kept");
                    }
                }
                let started = !n.location.is_empty()
                    && texting::download_mms(p, &n.location, sub, &n.transaction);
                let line = format!("mms: a notice came, SIM {sub}, started {started}");
                texts_log(p, &line);
                if !started {
                    let why = talk_logic::sent::mms_reason(None);
                    mms_failed(p, &n.transaction, &n.from, why);
                }
            }
            None
        }
        "mms_downloaded" if f.texting() => {
            let v: serde_json::Value = serde_json::from_str(&e.json).unwrap_or_default();
            let sub = v.get("sub").and_then(|x| x.as_i64()).unwrap_or(-1);
            // the download's id is the notice's transaction id (see "wap")
            let download_id = v
                .get("id")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let got = v
                .get("pdu")
                .and_then(|x| x.as_str())
                .and_then(talk_logic::rows::unbase64)
                .and_then(|b| talk::mms::read(&b));
            if let Some(m) = got.filter(|m| m.message_type == talk::mms::kind::RETRIEVE_CONF) {
                // blocked, muted, scam-checked and shown with Reply as a text is (0.24.4)
                let k = kept(p);
                let t = answers::mms_as_text(&m, &w("talk_picture"));
                let contact = contact_of(p, &t.address);
                let thread = texting::thread(p, std::slice::from_ref(&t.address));
                let muted = thread.is_some_and(|th| {
                    talk::extras::muted(&extras_text(&k, "muted"), now()).contains_key(&th)
                });
                let a = answers::text_in(&k, &t, contact.is_some(), muted, &cc);
                let row = if a.keep {
                    keep_mms_in(p, &m, thread)
                } else {
                    None
                };
                // the message (or nothing, blocked) in its notice's place
                forget_mms_notice(p, &download_id);
                let mut k = kept(p);
                k.set(talk_logic::sent::MMS_FAILED, &download_id, json!(null));
                let _ = k.save();
                if a.notify {
                    show_text(p, &k, &t, contact, &a, thread, row.as_deref());
                }
                // "got it" to the carrier
                let ack = talk::mms::notify_resp(&m.transaction);
                let _ = texting::send_mms(p, &talk_logic::rows::base64_of(&ack), sub, "ack");
            } else {
                // its notice stays, saying why and Try again; the notice says what to do (Android's own code, when
                // Plenty Core passes it on)
                // Plenty Core 0.35.0's MmsDownloaded and words for Android's code (why_not_sent's own)
                let d: telecom::MmsDownloaded = telecom::parse(&e.json);
                let answered = v.get("code").is_some();
                let line = format!("mms: download answer, code {}, http {}", d.code, d.http);
                texts_log(p, &line);
                if let Some(said) = d.why_not() {
                    texts_log(p, &format!("mms: {said}"));
                }
                let why = if answered {
                    telecom::failure_key(d.code, true)
                } else {
                    "talk_mms_why_other"
                };
                let from = mms_notice_sender(p, &download_id).unwrap_or_default();
                mms_failed(p, &download_id, &from, why);
            }
            None
        }
        "mms_sent" => {
            let s: Sent = telecom::parse(&e.json);
            if s.id.starts_with("content://mms") {
                let mut v = Map::new();
                let went = talk_logic::sent::sent_ok(s.code);
                v.insert("msg_box".into(), json!(if went { 2 } else { 5 }));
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
            // Text only for a number that can be trusted, once Declan was told where it goes (TALK-05)
            let k = kept(p);
            let v = answers::scam_verdict(&k, &cc, number, name.is_some());
            let text_back =
                answers::can_text_back(number, &cc, &v) && k.on(answers::TEXT_BACK_TOLD);
            match answers::missed(
                count,
                number,
                name.as_deref(),
                text_back,
                k.on(talk_logic::call_later::SHOWN),
            ) {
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

/// Keeps a picture message that arrived in Android's store (its notification is [`show_text`]'s).
fn keep_mms_in(p: &ShellPhone, m: &talk::mms::Pdu, thread: Option<i64>) -> Option<String> {
    let from = m.from.clone();
    let Some(thread) = thread else {
        p.log("mms: no conversation for it");
        return None;
    };
    let at = if m.date > 0 { m.date * 1000 } else { now() };
    let Some(row) = rows::insert(
        p,
        texting::address::MMS,
        &talk_logic::rows::mms_values(thread, at, 1, false, &m.transaction),
    ) else {
        p.log("mms: it couldn't be kept");
        return None;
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
    Some(row)
}

/// A text or picture message's notification, as a message (Plenty Core 0.34.5's `show_message`, Fossify's way):
/// Android's conversation style with the sender as a person (their contact's address, else `tel:`, and whether
/// they're starred), so Do Not Disturb's "messages from contacts" and "starred contacts" let it through; one notice
/// and one conversation shortcut per thread, a second text adding to it; the scam check's warning in its title; Reply
/// (the quick replies offered), Copy the code and Mark as read, as 0.20.4's; Delete in Reply's place for a sender
/// that can't be answered.
fn show_text(
    p: &ShellPhone,
    k: &Kept,
    t: &SmsIn,
    contact: Option<Person>,
    a: &answers::TextIn,
    thread: Option<i64>,
    row: Option<&str>,
) {
    lock_words(p, &talk_logic::pages::lock_screen(k));
    let channel = text_channel(p, k, &t.address);
    let person = person_for(contact, &t.address);
    let mut title = person.name.clone();
    let warning = answers::verdict_words(&a.verdict);
    if !warning.is_empty() {
        title = format!("{title} · {warning}");
    }
    let b = answers::text_buttons(k, &t.address, a.code.as_deref(), row);
    let note = plenty_shell::notify::Notice {
        id: text_note(&t.address),
        channel,
        title,
        text: t.body.clone(),
        actions: b.actions,
        open: format!("text:{}", t.address),
        ..plenty_shell::notify::Notice::default()
    };
    let message = Message {
        lines: vec![Line {
            text: t.body.clone(),
            at_ms: if t.date > 0 { t.date } else { now() },
            from: Some(person.clone()),
        }],
        shortcut: text_shortcut(thread, &t.address),
        shortcut_label: person.name.clone(),
        keep_earlier: true,
        ..Message::one(person)
    };
    let reply = b
        .reply
        .map(|(id, label, choices)| plenty_shell::notify::Reply { id, label, choices });
    if let Err(e) = plenty_shell::notify::show_message(p, &note, &message, reply.as_ref()) {
        p.log(&format!("texts: the notification couldn't be shown: {e}"));
    }
}

/// After a reply from the notification: the notice again, quietly, with the reply as a line from this phone, so it
/// shows the reply went (Fossify's way; Android shows a spinner until the notice comes back).
fn replied(p: &ShellPhone, note: i32, to: &str, words: &str) {
    let k = kept(p);
    let person = person_for(contact_of(p, to), to);
    let thread = texting::thread(p, &[to.to_string()]);
    let b = answers::text_buttons(&k, to, None, None);
    let notice = plenty_shell::notify::Notice {
        id: note,
        channel: text_channel(p, &k, to),
        title: person.name.clone(),
        text: words.to_string(),
        actions: b.actions,
        open: format!("text:{to}"),
        silent: true,
        ..plenty_shell::notify::Notice::default()
    };
    let message = Message {
        lines: vec![Line {
            text: words.to_string(),
            at_ms: now(),
            from: None,
        }],
        shortcut: text_shortcut(thread, to),
        shortcut_label: person.name.clone(),
        keep_earlier: true,
        ..Message::one(person)
    };
    let reply = b
        .reply
        .map(|(id, label, choices)| plenty_shell::notify::Reply { id, label, choices });
    if plenty_shell::notify::show_message(p, &notice, &message, reply.as_ref()).is_err() {
        let _ = plenty_shell::notify::cancel(p, note);
    }
}

/// A text that didn't send (Fossify's "Message not sent"): a message notice that opens the conversation, its words
/// as a line from this phone. `row` is the text's row in Android's store.
fn not_sent(p: &ShellPhone, row: &str, why: Option<String>) {
    let q = Query::new(row)
        .columns(&["address", "body", "thread_id"])
        .max(1);
    let Some(r) = rows::query(p, &q).and_then(|r| r.into_iter().next()) else {
        p.log("texts: one didn't send (its row couldn't be read)");
        return;
    };
    let text = |k: &str| match r.get(k) {
        Some(serde_json::Value::String(x)) => x.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };
    let (to, body) = (text("address"), text("body"));
    if to.is_empty() {
        return;
    }
    let thread = text("thread_id").parse::<i64>().ok();
    let k = kept(p);
    let person = person_for(contact_of(p, &to), &to);
    let mut line = fill("talk_not_sent_line", &[body.as_str()]);
    if let Some(why) = why.filter(|w| !w.is_empty()) {
        line = format!("{line}\n{why}");
    }
    let notice = plenty_shell::notify::Notice {
        id: not_sent_note(&to),
        channel: text_channel(p, &k, &to),
        title: w("talk_message_not_sent"),
        text: line.clone(),
        open: format!("text:{to}"),
        ..plenty_shell::notify::Notice::default()
    };
    let message = Message {
        lines: vec![Line {
            text: line,
            at_ms: now(),
            from: None,
        }],
        shortcut: text_shortcut(thread, &to),
        shortcut_label: person.name.clone(),
        ..Message::one(person)
    };
    if let Err(e) = plenty_shell::notify::show_message(p, &notice, &message, None) {
        p.log(&format!(
            "texts: the not-sent notice couldn't be shown: {e}"
        ));
    }
}

/// The not-sent notice's number for a person (one per person, apart from their texts' notice).
/// The answers for long texts' parts until each one's last part's comes (0.25.0, [`talk_logic::sent::Parts`]).
static PARTS: std::sync::Mutex<Option<talk_logic::sent::Parts>> = std::sync::Mutex::new(None);

/// One part's sent answer: `Some(went)` once the text's last part's is in.
fn part_answer(id: &str, last: bool, code: i64) -> Option<bool> {
    let mut parts = PARTS.lock().ok()?;
    let parts = parts.get_or_insert_with(Default::default);
    parts.part(id, last, code)
}

/// A line for the phone's log and the texts' own log (`talk_logic::sent::LOG_FILE`, in Send feedback's details), so
/// why a text or a picture message didn't go can be shared without a cable (0.25.0).
fn texts_log(p: &ShellPhone, line: &str) {
    p.log(line);
    let Some(dir) = p.files() else {
        return;
    };
    let path = dir.join(talk_logic::sent::LOG_FILE);
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let at = now();
    let offset = plenty_shell::zone::PhoneZone::new(p).offset(at);
    let _ = std::fs::write(&path, talk_logic::sent::log_with(&old, line, at, offset));
}

/// The SIM a picture message's notice came to (its row's `sub_id`), or -1 for the phone's own choice.
fn mms_notice_sub(p: &ShellPhone, transaction: &str) -> i64 {
    let q = Query::new(texting::address::MMS)
        .columns(&["sub_id"])
        .filter(MMS_NOTICE_ROWS, &[transaction])
        .max(1);
    let row = rows::query(p, &q).and_then(|r| r.into_iter().next());
    match row.as_ref().and_then(|r| r.get("sub_id")) {
        Some(serde_json::Value::Number(n)) => n.as_i64().unwrap_or(-1),
        Some(serde_json::Value::String(s)) => s.parse().unwrap_or(-1),
        _ => -1,
    }
}

/// A text row's number, to put its notice right.
fn text_address(p: &ShellPhone, row: &str) -> Option<String> {
    let q = Query::new(row).columns(&["address"]).max(1);
    let r = rows::query(p, &q)?.into_iter().next()?;
    r.get("address")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|a| !a.is_empty())
}

fn not_sent_note(address: &str) -> i32 {
    text_note(&format!("not sent {address}"))
}

/// The picture message notice rows ("Tap to download", `m_type` 130) for a download, by its transaction id.
const MMS_NOTICE_ROWS: &str = "m_type = 130 AND tr_id = ?";

/// Takes away a picture message's notice row once the message came (or was blocked).
fn forget_mms_notice(p: &ShellPhone, transaction: &str) {
    if transaction.is_empty() {
        return;
    }
    let _ = rows::delete(p, texting::address::MMS, MMS_NOTICE_ROWS, &[transaction]);
}

/// Who sent the picture message a notice row is waiting for.
fn mms_notice_sender(p: &ShellPhone, transaction: &str) -> Option<String> {
    if transaction.is_empty() {
        return None;
    }
    let q = Query::new(texting::address::MMS)
        .columns(&["_id"])
        .filter(MMS_NOTICE_ROWS, &[transaction])
        .max(1);
    let id = rows::query(p, &q)?
        .first()
        .and_then(|r| r.get("_id"))
        .map(|v| v.to_string().trim_matches('"').to_string())?;
    let addr = Query::new(&format!("{}/{id}/addr", texting::address::MMS))
        .columns(&["address"])
        .filter("type = 137", &[])
        .max(1);
    rows::query(p, &addr)?
        .first()
        .and_then(|r| r.get("address"))
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|a| !a.is_empty())
}

/// A text's delivery status in Android's store (`Telephony.Sms.STATUS`): done, still trying, failed.
mod texting_status {
    pub const DONE: i64 = 0;
    pub const PENDING: i64 = 32;
    pub const FAILED: i64 = 64;
}

/// A picture message the carrier offered but that couldn't be downloaded: said, so it's never missed silently.
/// A picture message that couldn't be downloaded (0.25.0): why is kept by its transaction id, so its row in the
/// conversation says so with Try again, and the notice says what to do.
fn mms_failed(p: &ShellPhone, transaction: &str, from: &str, why: &str) {
    let mut k = kept(p);
    k.set(talk_logic::sent::MMS_FAILED, transaction, json!(why));
    let _ = k.save();
    texts_log(p, &format!("mms: not downloaded: {}", w(why)));
    crate::texts_changed();
    crate::conversation_changed();
    picture_failed(p, from, why);
}

fn picture_failed(p: &ShellPhone, from: &str, why: &str) {
    if from.is_empty() {
        return;
    }
    let k = kept(p);
    let title = name_of(p, from).unwrap_or_else(|| talk::numbers::format_au(from));
    let note = plenty_shell::notify::Notice {
        id: text_note(from),
        channel: text_channel(p, &k, from),
        title,
        text: fill("talk_mms_failed_note", &[&w(why)]),
        open: format!("text:{from}"),
        ..plenty_shell::notify::Notice::default()
    };
    let _ = plenty_shell::notify::show_notice(p, &note);
}

// ---------------------------------------------------------------- Plenty Connect and other sync (handover §9.2)

/// Android's stores as sync sees them.
struct Hook<'a>(&'a ShellPhone);

impl talk_logic::sync::Stores for Hook<'_> {
    fn now(&self) -> i64 {
        now()
    }
    // 0.25.8: Plenty Connect's contacts live in Talk's store, encrypted with the app's data
    fn contacts_in_talk(&self) -> bool {
        true
    }
    fn query(&self, q: &Query) -> Option<Vec<rows::Row>> {
        rows::query(self.0, q)
    }
    fn call_log(&self) -> String {
        telecom::call_log(self.0, 20_000)
    }
    fn add_call(&self, json: &str) -> String {
        telecom::add_call(self.0, json)
    }
    fn delete_calls(&self, ids: &[String]) -> bool {
        telecom::delete_calls(self.0, ids) >= 0
    }
    fn insert(&self, uri: &str, values: &Map<String, serde_json::Value>) -> Option<String> {
        rows::insert(self.0, uri, values)
    }
    fn batch(&self, ops: &[rows::Op]) -> Option<Vec<String>> {
        rows::batch(self.0, talk_logic::rows::CONTACTS_AUTHORITY, ops)
    }
    fn batch_why(&self, ops: &[rows::Op]) -> Result<Vec<String>, String> {
        rows::batch_why(self.0, talk_logic::rows::CONTACTS_AUTHORITY, ops)
    }
    fn delete(&self, uri: &str, filter: &str, args: &[&str]) -> bool {
        rows::delete(self.0, uri, filter, args).is_some()
    }
    fn thread_for(&self, number: &str) -> Option<i64> {
        texting::thread(self.0, &[number.to_string()])
    }
    fn holds_both(&self) -> bool {
        telecom::holds(self.0, Role::Dialer) && telecom::holds(self.0, Role::Sms)
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
    fn add_calls(&self, json: &str) -> Option<Vec<Option<String>>> {
        telecom::add_calls(self.0, json)
    }
    fn add_texts(&self, json: &str) -> Option<Vec<Option<String>>> {
        texting::add_texts(self.0, json)
    }
    /// Contacts Talk makes from Plenty Connect go under the Plenty account (Plenty Core 0.34.9: Android 16 refuses
    /// them in the phone itself when the default is Google, and the cloud never takes them); the phone's default
    /// only if Android won't make it. Declan's own contacts are never moved.
    fn contact_account(&self) -> (String, String) {
        match plenty_shell::accounts::ensure_plenty_account(self.0) {
            Ok(a) => (a.name, a.kind),
            Err(why) => {
                self.0.log(&format!("sync: the Plenty account: {why}"));
                plenty_shell::contacts::default_account(self.0)
                    .map(|a| (a.name, a.kind))
                    .unwrap_or_default()
            }
        }
    }
}

/// One write into Android's stores at a time (a round's, a waiting one's, another device's).
static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// Set while Allow or Try again adds the contacts that waited: the card says "Adding…" meanwhile (0.25.0).
static ADDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What the phone lets the app write now: contacts, calls (the phone role), texts (the texting role).
fn allowed(p: &ShellPhone) -> [bool; 3] {
    [
        plenty_shell::permission::has(p, "android.permission.WRITE_CONTACTS"),
        telecom::holds(p, Role::Dialer),
        telecom::holds(p, Role::Sms),
    ]
}

/// 0.24.6: what Plenty Connect brought that couldn't be written into Android's stores yet (joined before the
/// permissions and roles were given, as Talk 0.24.3 did on 24 Dec) is written as soon as the phone allows it, and
/// 0.24.6's first start writes the mirror 0.24.3 pulled ([`talk_logic::sync::migrate_0246`]); then a backup's calls
/// and texts that waited for the roles. Away from the screen. How many things went in.
fn write_waiting(p: &ShellPhone) -> usize {
    let joined = client(p).is_some_and(|c| c.is_joined());
    let mut written = 0;
    if let Ok(_one) = WRITING.lock() {
        let mut k = kept(p);
        if talk_logic::sync::migrate_0246(&mut k, joined) {
            p.log("sync: 0.24.6 writes what Plenty Connect brought");
        }
        let can = allowed(p);
        if joined && talk_logic::sync::should_write(&k, can, now()) {
            let home = talk_sync(p).is_none_or(|a| a.home());
            written = talk_logic::sync::write_back_all_for(&mut k, &Hook(p), home);
            talk_logic::sync::wrote_with(&mut k, can, now());
            p.log(&format!(
                "sync: wrote {written} waiting things into the phone's stores"
            ));
            // the Plenty Connect page and the join's Got it page stop saying so at once
            if let Some(app) = talk_sync(p) {
                plenty_sync::round::refresh_waiting(app.as_ref());
            }
        }
    }
    written + crate::backups::bring_in_waiting(p)
}

/// Writes the contacts that waited now, whatever the hour's rest ([`talk_logic::sync::should_write`]): the words for
/// the page, "10 contacts added", or why they're still waiting.
fn write_contacts_now(p: &ShellPhone) -> String {
    let redraw = || {
        if let Some(app) = talk_sync(p) {
            plenty_sync::round::refresh_waiting(app.as_ref());
        }
    };
    ADDING.store(true, std::sync::atomic::Ordering::SeqCst);
    redraw();
    let words = write_contacts(p);
    ADDING.store(false, std::sync::atomic::Ordering::SeqCst);
    redraw();
    words
}

/// [`write_contacts_now`]'s work.
fn write_contacts(p: &ShellPhone) -> String {
    let before = talk_logic::sync::waiting(&kept(p)).contacts;
    if let Ok(_one) = WRITING.lock() {
        let mut k = kept(p);
        let home = talk_sync(p).is_none_or(|a| a.home());
        talk_logic::sync::write_back_all_for(&mut k, &Hook(p), home);
        talk_logic::sync::wrote_with(&mut k, allowed(p), now());
    }
    let after = talk_logic::sync::waiting(&kept(p));
    let added = before.saturating_sub(after.contacts);
    p.log(&format!("sync: {added} of {before} waiting contacts added"));
    if after.contacts == 0 || added > 0 {
        talk_logic::pages::contacts_added(added)
    } else {
        if allowed(p)[0] {
            talk_logic::pages::refused_words(after.contacts)
        } else {
            let app = flavour(p).name();
            talk_logic::sync::waiting_words_for(after, app, false).unwrap_or_default()
        }
    }
}

static CLIENT: std::sync::OnceLock<Option<std::sync::Arc<plenty_sync::Client>>> =
    std::sync::OnceLock::new();
/// One sync at a time.
static SYNCING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Plenty Connect's client (details in the app's `connect` folder, 0.20.4's taken over once; a Keystore key).
fn client(p: &ShellPhone) -> Option<std::sync::Arc<plenty_sync::Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store =
                std::sync::Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            if let Some(dir) = files.parent() {
                use plenty_sync::shared_contacts as shared;
                let left = plenty_store::takeover::read_left(
                    dir,
                    &[
                        "plenty_connect",
                        shared::KOTLIN_PREFS,
                        shared::KOTLIN_PULL_PREFS,
                    ],
                );
                let plain = |name: &str| -> std::collections::BTreeMap<String, serde_json::Value> {
                    left.prefs
                        .get(name)
                        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
                        .unwrap_or_default()
                };
                // 0.20.4's shared contacts: the same private contacts stay in step, nothing comes down twice
                let n = shared::take_over(
                    store.as_ref(),
                    &plain(shared::KOTLIN_PREFS),
                    &plain(shared::KOTLIN_PULL_PREFS),
                )
                .unwrap_or(0);
                if n > 0 {
                    p.log(&format!("connect: took over {n} shared contacts"));
                }
                if let Some(old) = left.prefs.get("plenty_connect") {
                    let old: std::collections::BTreeMap<String, serde_json::Value> =
                        old.iter().map(|(k, v)| (k.clone(), v.plain())).collect();
                    let n = plenty_sync::client::take_over(store.as_ref(), &old).unwrap_or(0);
                    p.log(&format!("connect: took over {n} details"));
                }
            }
            let app = flavour(p).id();
            let key =
                plenty_shell::android::KeystoreKey::for_phone(p, &plenty_shell::key_alias(app))
                    .ok()?;
            let info = plenty_sync::AppInfo {
                app: app.into(),
                version: talk_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(std::sync::Arc::new(plenty_sync::Client::new(
                info,
                std::sync::Arc::new(plenty_sync::http::UreqHttp::new()),
                std::sync::Arc::new(key),
                store,
                std::sync::Arc::new(plenty_sync::SystemClock),
            )))
        })
        .clone()
}

/// Sync with another device's keep (0.20.4's settings taken over once).
fn sync_keep(p: &ShellPhone) -> Option<std::sync::Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: std::sync::OnceLock<std::sync::Arc<plenty_sync::phone::keep::Keep>> =
        std::sync::OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    if !keep.has_status() {
        let xml = p
            .files()
            .and_then(|f| {
                f.parent()
                    .map(|d| d.join("shared_prefs/plenty_connect_othersync.xml"))
            })
            .and_then(|f| std::fs::read_to_string(f).ok());
        let prefs: Map<String, serde_json::Value> = xml
            .and_then(|x| plenty_store::takeover::read_prefs(&x).ok())
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
            .unwrap_or_default();
        keep.take_over(&prefs);
    }
    Some(KEEP.get_or_init(|| std::sync::Arc::new(keep)).clone())
}

const SYNC_FILE: &str = "talk_sync";

/// Talk's data for Plenty Core's one round (Plenty Core 0.34.0): the mirror of Android's contacts, calls and texts in
/// Plenty Core's store, beside the scam reports. Core runs every round (after joining, every 15 minutes, Sync now,
/// another app's door) and keeps the honest status; Talk's part is around it:
/// - before sending: the contacts shared with you, then Android's records into the mirror ([`talk_logic::sync::scan_all`]);
/// - after fetching: what came down written into Android's stores ([`talk_logic::sync::write_back_all`]), then a quick
///   sync with paired devices.
///
/// Only one of the four apps on a phone sends and writes Android's stores (TALK-04, TALK-05): the first joined of
/// Talk, Contacts, Phone and Messages.
pub(crate) struct TalkSync {
    phone: ShellPhone,
    /// The same phone, kept for good (the family door's asks need it).
    fixed: &'static ShellPhone,
    client: std::sync::Arc<plenty_sync::Client>,
    store: plenty_store::Store,
    /// The family store (TALK-05) in the same store, offered to the other three through the door.
    extras: plenty_store::extras::OwnedExtras,
    /// The family store's own handle, so Lock the data on this phone can set its key.
    shared: std::sync::Arc<plenty_store::Store>,
    dir: PathBuf,
    restored: std::sync::atomic::AtomicBool,
}

/// The apps that may use the family store held here (Plenty Core's door: a debug build's `.debug` is left off).
const EXTRAS_MEMBERS: [&str; 4] = [
    "org.plentysoftware.talk",
    "org.plentysoftware.phone",
    "org.plentysoftware.messages",
    "org.plentysoftware.contacts",
];

/// One exchange of colours and call notes with the family store at a time.
static EXCHANGING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// How long the answer to "which of the four writes Android's stores" is kept before the others are asked again.
const HOME_FOR_MS: i64 = 10 * 60 * 1000;

impl TalkSync {
    /// Sharing my card (X7): the photo first (once, by its hash), then the household copy into the store for the
    /// round. A photo that couldn't go waits for the next round, and the copy with it, so it never drops the photo.
    fn send_my_card(&self, k: &mut Kept) {
        use talk_logic::my_card as m;
        let p = &self.phone;
        let person = self.client.person_id().unwrap_or_default();
        let card = m::get(&self.store);
        let photo = card.as_ref().and_then(|c| m::photo_to_send(c, &*k));
        let sent = k
            .get(m::SERVER_FILE, m::PHOTO_SENT)
            .and_then(|v| v.as_str().map(str::to_string));
        let hash = match photo {
            None => None,
            Some((_, _, hash)) if sent.as_deref() == Some(hash.as_str()) => Some(hash),
            Some((bytes, kind, hash)) => match self.client.upload("/api/v1/files", &bytes, kind) {
                Ok(a) if a.get("hash").and_then(|h| h.as_str()) == Some(hash.as_str()) => {
                    Some(hash)
                }
                Ok(_) => {
                    p.log("my card: the photo's hash didn't match");
                    return;
                }
                Err(e) => {
                    p.log(&format!("my card: the photo didn't go ({})", e.code));
                    return;
                }
            },
        };
        k.set(m::SERVER_FILE, m::PHOTO_SENT, json!(hash));
        let _ = k.save();
        if m::publish(&self.store, &*k, &person, hash.as_deref(), now()) {
            p.log("my card: the household copy changed");
        }
    }

    /// The family's card photos (X7): each one not here yet, fetched once and kept by its hash.
    fn fetch_card_photos(&self) {
        let person = self.client.person_id().unwrap_or_default();
        for fc in talk_logic::my_card::family_cards(&self.store, &person) {
            let Some(h) = fc.photo else {
                continue;
            };
            if self.store.has_file(&h) {
                continue;
            }
            match self
                .client
                .download(&format!("/api/v1/files/{}", h.as_str()))
            {
                Ok(b)
                    if b.len() <= talk_logic::my_card::PHOTO_MOST
                        && talk_logic::my_card::photo_type(&b).is_some() =>
                {
                    let _ = self.store.save_file_checked(&h, &mut b.as_slice());
                }
                Ok(_) => self.phone.log("my card: a family photo wasn't a picture"),
                Err(e) => self
                    .phone
                    .log(&format!("my card: a family photo: {}", e.code)),
            }
        }
    }

    /// The data key on both of this sync's stores (Lock the data on this phone), or forgotten with None.
    fn use_data_key(&self, key: Option<talk_logic::kept::DataKey>) {
        let _ = self.store.set_data_key(key.clone());
        let _ = self.shared.set_data_key(key);
    }

    fn new(p: &ShellPhone) -> Option<TalkSync> {
        let client = client(p)?;
        let dir = p.files()?.join("talk");
        let shared = std::sync::Arc::new(talk_logic::kept::open_store(&dir.join("store"))?);
        let person = client.person_id();
        let extras = plenty_store::extras::OwnedExtras::new(shared.clone(), person.as_deref());
        // made once (the round's data is kept for good), so the door's asks can hold it
        let fixed: &'static ShellPhone = Box::leak(Box::new(p.without_screen().ok()?));
        Some(TalkSync {
            phone: p.without_screen().ok()?,
            fixed,
            client,
            store: talk_logic::kept::open_store(&dir.join("store"))?,
            shared,
            extras,
            dir,
            restored: std::sync::atomic::AtomicBool::new(false),
        })
    }

    /// TALK-05: runs `f` with the family store for colours and call notes and the app holding it: the first of the
    /// four here, in the family's order (Talk, Contacts, Phone, Messages), that holds one; this app's own when none
    /// before it does. Off the screen's thread (each ask waits up to 5 seconds).
    fn with_extras<R>(&self, f: impl FnOnce(&str, &dyn FamilyStore) -> R) -> R {
        let me = flavour(&self.phone);
        let debug = plenty_shell::phone::package(&self.phone)
            .unwrap_or_default()
            .ends_with(".debug");
        for other in Flavour::HOME_ORDER {
            if other == me {
                break;
            }
            let pkg = other.package(debug);
            if let Some(remote) = plenty_shell::family::family_store(self.fixed, &pkg) {
                return f(&pkg, &remote);
            }
        }
        f(&me.package(debug), &self.extras)
    }

    /// Whether this app holds the family store (it then syncs it as `talk-extras`).
    fn holds_extras(&self) -> bool {
        let me = flavour(&self.phone).package(false);
        self.with_extras(|host, _| host.trim_end_matches(".debug") == me)
    }

    /// One exchange of colours and call notes with the family store; how many came here (TALK-05). `full`: look
    /// at everything there again (each Plenty Connect round), not only what's new. The phone's contacts and call log
    /// are read only when something needs them.
    fn exchange_extras(&self, full: bool) -> usize {
        let _one = EXCHANGING.lock().unwrap_or_else(|e| e.into_inner());
        let p = &self.phone;
        let mut book = || talk_logic::family_extras::book_from(&Hook(p));
        self.with_extras(|host, family| {
            let mut k = kept(p);
            let (sent, taken) =
                talk_logic::family_extras::exchange_with(&mut k, &mut book, family, host, full);
            let _ = k.save();
            if sent + taken > 0 {
                p.log(&format!("family store: sent {sent}, took {taken}"));
            }
            taken
        })
    }

    /// Whether this app sends and writes Android's stores: Talk always; another of the four only when none before
    /// it in the family's order is joined here (asked through their doors, the answer kept ten minutes).
    fn home(&self) -> bool {
        let me = flavour(&self.phone);
        if me == Flavour::Talk {
            return true;
        }
        let mut k = kept(&self.phone);
        let at = k
            .get(SYNC_FILE, "home_at")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        if let Some(home) = k.get(SYNC_FILE, "home").and_then(|v| v.as_bool()) {
            if (now() - at).abs() < HOME_FOR_MS {
                return home;
            }
        }
        let debug = plenty_shell::phone::package(&self.phone)
            .unwrap_or_default()
            .ends_with(".debug");
        let joined: Vec<Flavour> = Flavour::HOME_ORDER
            .iter()
            .copied()
            .take_while(|f| *f != me)
            .filter(|f| {
                plenty_shell::family::ask(&self.phone, &f.package(debug), "status", None, None)
                    .is_some_and(|b| plenty_sync::family::Status::from_bundle(&b).joined)
            })
            .collect();
        let home = talk_logic::sync::syncs_android_stores(me, &joined);
        k.set(SYNC_FILE, "home", json!(home));
        k.set(SYNC_FILE, "home_at", json!(now()));
        let _ = k.save();
        self.phone.log(&format!(
            "sync: {} writes the phone's contacts, calls and texts",
            if home {
                "this app"
            } else {
                "another of the four"
            }
        ));
        home
    }

    /// The collections this round carries, by name.
    fn names(&self) -> Vec<&'static str> {
        let k = kept(&self.phone);
        // the app that writes Android's stores sends contacts, calls and texts; the others their own private
        // contacts (in the contacts collection, as 0.22.0 sent them)
        let mut out = if self.home() {
            talk_logic::sync::sending(&k, &talk_logic::sync::CONNECT)
        } else {
            talk_logic::sync::sending(&k, &[talk::records::CONTACTS])
        };
        // scam reports once the server keeps them (its last hello said so); until then they wait here
        if k.get(SYNC_FILE, "server_scam").and_then(|v| v.as_bool()) == Some(true) {
            out.push(talk_logic::kept::coll::SCAM);
        }
        // the household's My cards (X7), in their own collection, once the server keeps them
        if self.home() && talk_logic::my_card::server_said(&k, talk_logic::my_card::SERVER_CARDS) {
            out.push(talk_logic::my_card::SHARED);
        }
        // colours and call notes (TALK-05), from the app holding the family store, once the server keeps them
        let extras = talk_logic::family_extras::COLLECTION;
        if plenty_sync::extras::collection(&self.client, extras).is_some() && self.holds_extras() {
            out.push(extras);
        }
        out
    }
}

impl plenty_model::source::SyncSource for TalkSync {
    fn collections(&self) -> Vec<String> {
        self.names().into_iter().map(str::to_string).collect()
    }
    fn pending(
        &self,
        collection: &str,
    ) -> Result<Vec<plenty_model::source::Pending>, plenty_model::source::SourceError> {
        self.store.pending(collection)
    }
    fn sent(
        &self,
        collection: &str,
        id: &str,
        rev: i64,
        mark: u64,
    ) -> Result<(), plenty_model::source::SourceError> {
        self.store.sent(collection, id, rev, mark)
    }
    fn apply(
        &self,
        record: &talk_logic::sync::SyncRecord,
    ) -> Result<(), plenty_model::source::SourceError> {
        // someone else's shared contacts are kept as private contacts by Core's shared_contacts, never as yours
        if plenty_sync::shared_contacts::handles(&self.client, record) {
            return Ok(());
        }
        self.store.apply(record)
    }
    fn open_file(
        &self,
        hash: &plenty_model::source::FileHash,
    ) -> Result<Box<dyn std::io::Read + Send>, plenty_model::source::SourceError> {
        self.store.open_file(hash)
    }
    fn save_file(
        &self,
        hash: &plenty_model::source::FileHash,
        data: &mut dyn std::io::Read,
    ) -> Result<(), plenty_model::source::SourceError> {
        self.store.save_file(hash, data)
    }
    fn stays_here(&self, change: &plenty_model::record::Change) -> bool {
        self.store.stays_here(change)
    }
    // the brake on mass deletes and Keep them (Plenty Core 0.35.0): the mirror counts, keeps back and writes back
    // as Core's store does; the write back into Android's own lists follows the round
    fn count(&self, collection: &str) -> Option<usize> {
        self.store.count(collection)
    }
    fn keep_back(
        &self,
        collection: &str,
        id: &str,
        mark: u64,
    ) -> Result<bool, plenty_model::source::SourceError> {
        self.store.keep_back(collection, id, mark)
    }
    fn write_back(
        &self,
        collection: &str,
        id: &str,
        data: &serde_json::Value,
    ) -> Result<bool, plenty_model::source::SourceError> {
        self.store.write_back(collection, id, data)
    }
}

/// Talk's restore, noting when anything came back (so it's written into Android's stores after the round).
struct Noting<'a>(
    talk_logic::sync::Restore<'a>,
    &'a std::sync::atomic::AtomicBool,
);

impl plenty_model::source::RestoreApp for Noting<'_> {
    fn restore_collections(&self) -> Vec<String> {
        self.0.restore_collections()
    }
    fn is_here(&self, record: &talk_logic::sync::SyncRecord, local_id: &str) -> bool {
        self.0.is_here(record, local_id)
    }
    fn restore(&self, record: &talk_logic::sync::SyncRecord) -> Option<String> {
        self.0.restore(record)
    }
    fn moved(&self, collection: &str, id: &str, rev: i64) {
        self.1.store(true, std::sync::atomic::Ordering::Relaxed);
        self.0.moved(collection, id, rev);
    }
    fn discard(&self, record: &talk_logic::sync::SyncRecord, local_id: &str) {
        self.0.discard(record, local_id);
    }
}

impl plenty_sync::round::SyncApp for TalkSync {
    fn collections(&self) -> Vec<plenty_sync::kinds::Collection> {
        self.names()
            .into_iter()
            .map(plenty_sync::kinds::Collection::things)
            .collect()
    }
    fn source(&self) -> &dyn plenty_model::source::SyncSource {
        self
    }
    fn restore(&self) -> Box<dyn plenty_model::source::RestoreApp + '_> {
        // your own things back from removed installs: this phone's keep their rows, another phone's come back as new
        // ones, matched by name and numbers first (decision 8)
        let same_phone: Vec<String> = self
            .client
            .restore_sources()
            .into_iter()
            .filter(|s| s.same_phone)
            .map(|s| s.prefix)
            .collect();
        Box::new(Noting(
            talk_logic::sync::Restore::new(
                &self.store,
                &self.client.prefix().unwrap_or_default(),
                &self.names(),
                same_phone,
            ),
            &self.restored,
        ))
    }
    fn client(&self) -> &plenty_sync::Client {
        &self.client
    }
    fn dir(&self) -> PathBuf {
        self.dir.clone()
    }
    fn before_push(&self) -> Result<(), plenty_sync::SyncError> {
        let p = &self.phone;
        let c = &self.client;
        let mut k = kept(p);
        // Lock the data on this phone without its key (0.25.3): no round, so nothing sealed is sent as deleted
        if k.locked_out() || talk_logic::kept::store_locked_out(&self.store) {
            p.log("sync: the data is locked and its key isn't here: no round");
            return Err(plenty_sync::SyncError::new("locked", w("talk_data_locked")));
        }
        let hello = c.hello().ok();
        k.set(
            SYNC_FILE,
            "server_scam",
            json!(talk_logic::sync::server_has(
                hello.as_ref(),
                talk_logic::kept::coll::SCAM
            )),
        );
        // Sharing my card (X7, 0.25.6): once the server keeps My cards in their own collection; the household copy
        // goes from the app that sends the contacts
        let cards = talk_logic::sync::server_has(hello.as_ref(), talk_logic::my_card::SHARED)
            && talk_logic::sync::server_feature(hello.as_ref(), "my-card");
        k.set(
            talk_logic::my_card::SERVER_FILE,
            talk_logic::my_card::SERVER_CARDS,
            json!(cards),
        );
        k.set(
            talk_logic::my_card::SERVER_FILE,
            talk_logic::my_card::SERVER_LINKS,
            json!(talk_logic::sync::server_feature(
                hello.as_ref(),
                "card-links"
            )),
        );
        let _ = k.save();
        if cards && self.home() {
            self.send_my_card(&mut k);
        }
        // contacts shared with you (the household's in "Family", groups shared with you), kept as private contacts
        if let Some(st) = &k.store {
            let book = talk_logic::shared::Book {
                store: st,
                now: now(),
            };
            match plenty_sync::shared_contacts::sync(c, &book, hello.as_ref()) {
                Ok(n) => p.log(&format!("shared contacts: got {n}")),
                Err(e) if e.code == "unreachable" => return Err(e),
                Err(e) => p.log(&format!("shared contacts: {}", e.code)),
            }
        }
        // what the scans need of Plenty Connect: this install's prefix, the people to share with, the private
        // contacts that are someone else's shared ones (never sent as yours)
        let people: Vec<String> = c.people().into_iter().map(|(id, _)| id).collect();
        talk_logic::sync::set_connect(
            &mut k,
            &c.prefix().unwrap_or_default(),
            &people,
            &plenty_sync::shared_contacts::local_ids(c),
        );
        // scam reports go under the person's id; those made before joining move there before they're first sent
        let person = c.person_id().unwrap_or_default();
        talk_logic::sync::set_person(&mut k, &person);
        if let Some(st) = &k.store {
            talk_logic::sync::rekey_scam(st, &person);
        }
        // colours and notes (TALK-05): under the person's id from now on, then the four apps' newest in step, and
        // into the contacts and calls the scan sends
        let joined_as = Some(person.as_str()).filter(|id| !id.is_empty());
        self.extras.set_person(joined_as);
        let _ = self.extras.rekey(talk_logic::family_extras::COLLECTION);
        if self.exchange_extras(true) > 0 {
            k = kept(p);
        }
        talk_logic::sync::scan_all_for(&mut k, &Hook(p), self.home());
        Ok(())
    }
    fn after_pull(&self, report: &plenty_sync::Report) -> Result<(), plenty_sync::SyncError> {
        let p = &self.phone;
        let restored = self
            .restored
            .swap(false, std::sync::atomic::Ordering::Relaxed);
        let can = allowed(p);
        // 0.24.6: also when something is still waiting to be written (a pull before the permissions and roles)
        let waiting = talk_logic::sync::should_write(&kept(p), can, now());
        if report.received > 0 || restored || waiting {
            let n = match WRITING.lock() {
                Ok(_one) => {
                    let mut k = kept(p);
                    let n = talk_logic::sync::write_back_all_for(&mut k, &Hook(p), self.home());
                    talk_logic::sync::wrote_with(&mut k, can, now());
                    n
                }
                Err(_) => 0,
            };
            p.log(&format!("sync: wrote {n} into the phone's stores"));
            // for the restore check (Plenty Core 0.35.5): how many contacts are in Talk's own store, and pinned
            if let Some(st) = kept(p).store.as_ref() {
                let here = talk_logic::shared::phone_contacts(st);
                let pinned = here.iter().filter(|c| c.contact.starred).count();
                p.log(&format!(
                    "restore: contacts {} in Talk, {pinned} pinned",
                    here.len()
                ));
            }
            // what came down (another device's colours and notes, new calls their notes belong to) to the four apps
            self.exchange_extras(true);
            let mut k = kept(p);
            // too many deletes at once were held back: the status says so, in words
            let held = talk_logic::sync::held_deletes(&k);
            if let (true, Some(words)) = (held > 0, talk_logic::sync::held_words(&k)) {
                p.log(&format!("sync: held {held} deletes"));
                return Err(plenty_sync::SyncError::new("held-deletes", words));
            }
        }
        if sync_keep(p).is_some_and(|keep| keep.is_set_up(now())) {
            let _ = other_sync_here(p, plenty_sync::phone::runner::QUICK_MS, false);
        }
        // the family's own cards' photos (X7), once the server keeps My cards
        if self.home()
            && talk_logic::my_card::server_said(&kept(p), talk_logic::my_card::SERVER_CARDS)
        {
            self.fetch_card_photos();
        }
        // Ring a phone and I'm OK (TALK-03): each round (a push ping starts one too) fetches what waits
        household_round(p);
        // an emptied bin is gone from the server too, once this round has sent the deletes (0.25.5)
        forget_round(p, &self.client);
        Ok(())
    }
    fn left(&self) {
        // shared contacts stay as ordinary private contacts; nothing is in step any more
        let _ = plenty_sync::shared_contacts::forget(&self.client);
        // colours and notes stay here, on this phone only again
        self.extras.set_person(None);
    }
    fn waiting(&self) -> Option<String> {
        // 0.24.6: what came down and can't go into the phone yet, said until it's in
        talk_logic::sync::waiting_words_for(
            talk_logic::sync::waiting(&kept(&self.phone)),
            flavour(&self.phone).name(),
            allowed(&self.phone)[0],
        )
    }
    fn progress_of(&self, brought_down: usize, of: Option<usize>) {
        self.phone
            .log(&format!("sync: {brought_down} brought down so far"));
        // the join's Getting page: "1,240 of 5,120 brought in" (Plenty Core 0.34.7; "so far" from an older server)
        let house = self
            .client
            .server_name()
            .unwrap_or_else(|| w("plenty_connect"));
        crate::join_getting(plenty_ui::join_start::getting_of(&house, brought_down, of));
    }
    fn family_store(&self) -> Option<plenty_sync::family_store::Shared<'_>> {
        Some(plenty_sync::family_store::Shared {
            store: &self.extras,
            members: &EXTRAS_MEMBERS,
        })
    }
    /// My card (T24, 0.25.6) for the other Plenty apps on the phone: none while Settings › Contacts › My card is off
    fn my_card(&self) -> Option<plenty_sync::family::MyCard> {
        let k = kept(self.fixed);
        if !k.on(talk_logic::my_card::SHOWN) {
            return None;
        }
        k.store
            .as_ref()
            .and_then(talk_logic::my_card::get)
            .map(|c| talk_logic::my_card::for_apps(&c))
    }
}

/// Talk's data for the round, made once (the screen, the background job and the door share it).
/// The clash shown (its kind and id), so the one settled is the one the person read.
static CLASH_SHOWN: std::sync::Mutex<Option<(String, String)>> = std::sync::Mutex::new(None);

/// Opens the newest sync clash side by side (0.25.2, Plenty Core 0.35.0, K8). Off the screen's thread.
fn open_newest_clash(p: &'static ShellPhone) {
    let Some(app) = talk_sync(p) else {
        return;
    };
    let Some(clash) = plenty_sync::clash::all(&app.client).into_iter().next() else {
        return;
    };
    let (name, kind) = talk_logic::pages::clash_name(&clash);
    let explain = plenty_ui::clash::explain(&name, &kind);
    let view = talk_logic::pages::clash_view(&clash);
    let (mine, theirs) = plenty_ui::clash::sides(&view, "", "", &talk_logic::pages::clash_label);
    if let Ok(mut shown) = CLASH_SHOWN.lock() {
        *shown = Some((clash.c.clone(), clash.id.clone()));
    }
    let _ = slint::invoke_from_event_loop(move || {
        crate::more::with_app(|w, _p, _s| crate::open_clash(w, &explain, mine, theirs));
    });
}

/// Keeps the version chosen for the clash shown (0 this phone's, 1 the other, 2 both), then closes it and shows
/// Plenty Connect's page again. Off the screen's thread.
fn settle_clash(p: &'static ShellPhone, keep: i32) {
    use plenty_sync::clash::Keep;
    let shown = CLASH_SHOWN.lock().ok().and_then(|s| s.clone());
    let (Some(app), Some((c, id))) = (talk_sync(p), shown) else {
        return;
    };
    let all = plenty_sync::clash::all(&app.client);
    let Some(clash) = all.iter().find(|x| x.c == c && x.id == id) else {
        return;
    };
    let keep = match keep {
        1 => Keep::Theirs,
        2 => Keep::Both,
        _ => Keep::Mine,
    };
    let failed = match plenty_sync::clash::settle(&app.client, &*app, clash, keep) {
        Ok(_) => false,
        Err(e) => {
            p.log(&format!("clash: couldn't keep it: {}", e.code));
            true
        }
    };
    if keep != Keep::Mine {
        let _ = plenty_shell::sync_job::run_now(p, plenty_sync::round::Why::SyncNow);
    }
    let _ = slint::invoke_from_event_loop(move || {
        crate::more::with_app(|w, _p, s| {
            w.set_clash_open(false);
            if failed {
                w.set_message(talk_logic::w("plenty_move_failed").into());
            }
            if w.get_screen() == crate::screen::SETTINGS {
                crate::show_settings(w, s);
            }
        });
    });
}

/// The first kind whose deletes wait on the brake (Plenty Core 0.35.0), with the app's sync.
fn brake_first(p: &ShellPhone) -> Option<(std::sync::Arc<TalkSync>, plenty_sync::brake::Held)> {
    let app = talk_sync(p)?;
    let all = plenty_sync::brake::waiting(&app.client);
    let first = all.into_iter().next()?;
    Some((app, first))
}

fn talk_sync(p: &ShellPhone) -> Option<std::sync::Arc<TalkSync>> {
    static SYNC: std::sync::OnceLock<Option<std::sync::Arc<TalkSync>>> = std::sync::OnceLock::new();
    SYNC.get_or_init(|| TalkSync::new(p).map(std::sync::Arc::new))
        .clone()
}

/// The `sync:` hook: Talk's data for Core's round.
fn sync_app(p: &ShellPhone) -> Option<std::sync::Arc<dyn plenty_sync::round::SyncApp>> {
    talk_sync(p).map(|s| s as std::sync::Arc<dyn plenty_sync::round::SyncApp>)
}

/// A voice message being recorded (C-T1): what the microphone has given so far, up to 2 minutes.
static RECORDED: std::sync::Mutex<Vec<i16>> = std::sync::Mutex::new(Vec::new());

/// Which play of a voice message is the one wanted: each play and each stop moves it on, and a play still going
/// stops when it isn't its turn any more (T11).
static VOICE_TURN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A voice message's sound (T11): 16-bit samples, their rate and channels, decoded by the phone's own decoder.
fn voice_sound(p: &ShellPhone, part: i64) -> Option<(Vec<i16>, u32, u16)> {
    let files = p.files()?;
    let bytes = rows::read(p, &talk_logic::voice::part_uri(part), 16 * 1024 * 1024)
        .and_then(|t| talk_logic::rows::unbase64(&t))
        .filter(|b| !b.is_empty())?;
    let turn = VOICE_TURN.load(std::sync::atomic::Ordering::SeqCst);
    let tmp = files.join(format!("voice-{part}-{turn}.audio"));
    std::fs::write(&tmp, &bytes).ok()?;
    let mut pcm = Vec::new();
    let mut spec = (8_000, 1);
    let decoded = plenty_shell::codec::decode(&tmp, |piece, rate, channels| {
        pcm.extend_from_slice(piece);
        spec = (rate, channels);
        // a carrier keeps voice messages to a few minutes: ten is plenty
        pcm.len() < 10 * 60 * 48_000 * 2
    });
    let _ = std::fs::remove_file(&tmp);
    decoded.ok()?;
    (!pcm.is_empty()).then_some((pcm, spec.0, spec.1))
}

/// Plays a voice message through the speaker from `from_ms`, a tenth of a second at a time, while it's still its
/// turn; `tick` hears where it is (-1: it couldn't play) and, at the end, that it ended.
fn voice_out(p: &ShellPhone, part: i64, from_ms: i64, turn: u64, tick: &dyn Fn(i64, bool)) {
    let mine = || VOICE_TURN.load(std::sync::atomic::Ordering::SeqCst) == turn;
    let Some((pcm, rate, ch)) = voice_sound(p, part) else {
        tick(-1, false);
        return;
    };
    if !mine() {
        return;
    }
    let Ok(out) = plenty_shell::audio::Output::open(rate, 1) else {
        tick(-1, false);
        return;
    };
    let out_rate = match out.rate() {
        0 => rate,
        r => r,
    };
    let sound = talk_logic::voice::for_speaker(&pcm, rate, ch, out_rate, from_ms);
    let _ = plenty_shell::audio::playing(p, true);
    if out.start().is_err() {
        let _ = plenty_shell::audio::playing(p, false);
        tick(-1, false);
        return;
    }
    let at = |played: i64| from_ms + played * 1000 / i64::from(out_rate.max(1));
    let step = (out_rate as usize / 10).max(1);
    let mut stopped = false;
    let mut stalls = 0;
    'all: for piece in sound.chunks(step) {
        let mut off = 0;
        while off < piece.len() {
            if !mine() {
                stopped = true;
                break 'all;
            }
            let rest = piece.get(off..).unwrap_or_default();
            match out.write(rest, std::time::Duration::from_millis(200)) {
                // the speaker took nothing for 5 seconds: it's stuck
                Ok(0) if stalls >= 25 => {
                    stopped = true;
                    break 'all;
                }
                Ok(0) => stalls += 1,
                Ok(n) => {
                    stalls = 0;
                    off += n;
                }
                Err(_) => {
                    stopped = true;
                    break 'all;
                }
            }
        }
        tick(at(out.played()), false);
    }
    if stopped {
        let _ = out.pause();
        let _ = out.flush();
    } else {
        // what's left in the speaker's buffer plays out
        let total = i64::try_from(sound.len()).unwrap_or(i64::MAX);
        for _ in 0..30 {
            if out.played() >= total || !mine() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if mine() {
            tick(at(total), true);
        }
    }
    let _ = plenty_shell::audio::playing(p, false);
}

/// One voicemail message turned into words, here on the phone: decoded by the phone's own decoder (voicemail is
/// AMR or AAC), then written down by whisper.cpp with the speech model. One at a time.
fn voicemail_words(p: &ShellPhone, uri: &str) -> Result<String, String> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().map_err(|_| w("talk_words_failed"))?;
    let files = p.files().ok_or_else(|| w("talk_words_failed"))?;
    let bytes = rows::read(p, uri, 32 * 1024 * 1024)
        .and_then(|t| talk_logic::rows::unbase64(&t))
        .filter(|b| !b.is_empty())
        .ok_or_else(|| w("talk_voicemail_fetching"))?;
    let tmp = files.join("voicemail-words.audio");
    std::fs::write(&tmp, &bytes).map_err(|_| w("talk_words_failed"))?;
    let mut pcm = Vec::new();
    let mut spec = (8_000, 1);
    let decoded = plenty_shell::codec::decode(&tmp, |piece, rate, channels| {
        pcm.extend_from_slice(piece);
        spec = (rate, channels);
        // a voicemail is a few minutes at most: half an hour of sound is plenty
        pcm.len() < 30 * 60 * 48_000
    });
    let _ = std::fs::remove_file(&tmp);
    decoded.map_err(|_| w("talk_voicemail_cant_play"))?;
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(2);
    let mut engine = plenty_transcribe::whisper::Whisper::default();
    talk_logic::speech::words_of(
        &mut engine,
        &talk_logic::speech::model_path(&files),
        &pcm,
        spec.0,
        spec.1,
        talk_logic::speech::threads(cores),
    )
}

/// One sync with paired devices and the folder.
fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner;
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return runner::Ran::default();
    };
    let Ok(_one) = SYNCING.lock() else {
        return runner::Ran::default();
    };
    let hook = Hook(p);
    let mut k = kept(p);
    // the same rule as Plenty Connect: only the first joined of the four sends Android's stores
    let home = talk_sync(p).is_none_or(|a| a.home());
    talk_logic::sync::scan_all_for(&mut k, &hook, home);
    let Some(st) = k.store.as_ref() else {
        return runner::Ran::default();
    };
    let joined = client(p).is_some_and(|c| c.is_joined());
    let phones = talk_logic::sync::Phones { store: st, joined };
    let name = plenty_shell::phone::device_name(p);
    let app = runner::App {
        app: flavour(p).id(),
        name: &name,
        collections: talk_logic::sync::sending(&k, &talk_logic::sync::COLLECTIONS)
            .iter()
            .map(|c| (*c).to_string())
            .collect(),
        store: &phones,
        phone: true,
        folder: true,
        files: false,
    };
    let open = |tree: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder + '_>> {
        Some(Box::new(plenty_shell::files::TreeFolder::new(p, tree)))
    };
    let password = || plenty_shell::secret::backup_password(p);
    let ran = runner::run(
        &keep, &app, &wifi, &open, &password, listen_ms, manual, &now,
    );
    if ran.changed > 0 {
        if let Ok(_one) = WRITING.lock() {
            talk_logic::sync::write_back_all_for(&mut k, &hook, home);
            talk_logic::sync::wrote_with(&mut k, allowed(p), now());
        }
    }
    ran
}

/// Joins the household with a join link opened from outside (the server's QR code read by the camera, or a link
/// tapped), with the name typed unless the code was made for a person, then the first round runs at once and the
/// repeat is set (Core's schedule). The household's name, or the problem in words. Called away from the screen.
fn join_with(
    p: &'static ShellPhone,
    link: &plenty_sync::link::JoinLink,
    name: Option<&str>,
) -> Result<String, String> {
    let app = talk_sync(p).ok_or_else(|| w("plenty_move_failed"))?;
    let c = &app.client;
    c.join(link, &plenty_shell::phone::device_name(p), name)
        .map_err(|e| e.message)?;
    match c.hello() {
        // the household's defaults onto the settings still at Use device default (Plenty Core 0.35.0), once
        Ok(hello) => {
            let mut k = kept(p);
            let changed = talk_logic::pages::at_join(&mut k, &hello);
            if !changed.is_empty() && k.save().is_ok() {
                p.log(&format!(
                    "join: the household's defaults, {}",
                    changed.len()
                ));
            }
        }
        Err(e) => p.log(&format!("join: joined, hello said {}", e.code)),
    }
    plenty_sync::state::SyncState::update(&app.dir, |s| {
        s.removed = false;
        s.first_pull_for = None;
    });
    let _ = plenty_shell::sync_job::ensure(p);
    // the first round fetches everything of yours, whatever an earlier join had fetched
    match plenty_sync::round::run(app.as_ref(), plenty_sync::round::Why::Resync) {
        Ok(o) => p.log(&format!(
            "join: done, brought back {}",
            o.counts().brought_down()
        )),
        Err(e) => p.log(&format!("join: joined, the first sync stopped: {}", e.code)),
    }
    Ok(c.server_name().unwrap_or_default())
}

/// The shared Settings pages for sync, built from what's kept now.
fn sync_page(p: &ShellPhone, id: &str) -> Option<plenty_ui::settings::Page> {
    use plenty_ui::settings::{self as s, ids};
    let n = now();
    if id == ids::CONNECT {
        let c = client(p);
        let k = kept(p);
        let encrypted = match c.as_ref() {
            Some(c) if c.needs_rejoin() => s::Encrypted::Rejoin,
            Some(c) if c.is_key_checked() => s::Encrypted::Yes,
            Some(c) if c.is_encrypted() => s::Encrypted::Unchecked,
            _ => s::Encrypted::No,
        };
        let mut connect = s::Connect {
            description: None,
            note: None,
            joined: c.as_ref().is_some_and(|c| c.is_joined()),
            needs_rejoin: c.as_ref().is_some_and(|c| c.needs_rejoin()),
            server: c.as_ref().and_then(|c| c.server_name()),
            person: c.as_ref().and_then(|c| c.person_name()),
            device: c.as_ref().and_then(|c| c.device_name()),
            home: c.as_ref().and_then(|c| c.home()),
            away: c.as_ref().and_then(|c| c.away()),
            // the quiet line saying which address is in use (Plenty Core 0.34.9)
            in_use: c.as_ref().and_then(|c| c.last_worked()),
            encrypted,
            last_sync: 0,
            now: n,
            last_problem: None,
            sync_now: s::SyncNow::Idle,
            waiting_for: None,
            every: plenty_shell::sync_job::minutes(p),
            kinds: sends_kinds(p, &k),
            stays_here: Vec::new(),
            welcome_back: None,
        };
        // the honest status, from Core's kept state (TALK-07): Syncing… while a round runs, what came down, the problem
        if let Some(app) = talk_sync(p) {
            // what waits, asked of the app now (Plenty Core 0.34.9), so a permission given meanwhile shows at once
            // the server's held deletes said plainly, never a question this phone can't answer yet (0.25.1)
            let mut state = plenty_sync::state::SyncState::read(&app.dir);
            state.refused = talk_logic::pages::plain_refusals(std::mem::take(&mut state.refused));
            plenty_ui::sync_status::fill_connect_live(&mut connect, &state, n, app.as_ref());
        }
        // contacts that can't go into the phone's contacts: a card with the one thing to do, at the top (0.25.0),
        // in place of the status card's sentence. The permission is read now, each time the page is drawn.
        let waits = talk_logic::sync::waiting(&k);
        let names = talk_logic::sync::refused_names(&k);
        let contacts_card = if ADDING.load(std::sync::atomic::Ordering::SeqCst) {
            talk_logic::pages::adding_section(waits.contacts)
        } else {
            talk_logic::pages::waiting_section(
                waits.contacts,
                flavour(p).name(),
                allowed(p)[0],
                &names,
            )
        };
        if contacts_card.is_some() && waits.calls + waits.texts == 0 {
            connect.waiting_for = None;
        }
        let mut page = s::connect(&connect);
        if let Some(card) = contacts_card {
            page.sections.insert(0, card);
        }
        // deletes held back (many at once from another phone): the one plain choice, Remove or Keep
        if let Some(words) = talk_logic::sync::held_words(&k) {
            page.sections.insert(
                1.min(page.sections.len()),
                s::Section {
                    label: None,
                    rows: vec![
                        s::Row::Note { text: words },
                        s::Row::Action {
                            title: w("talk_held_remove"),
                            info: None,
                            id: "held_remove",
                            value: None,
                            danger: true,
                            icon: None,
                        },
                        s::Row::Action {
                            title: w("talk_held_keep"),
                            info: None,
                            id: "held_keep",
                            value: None,
                            danger: false,
                            icon: None,
                        },
                    ],
                },
            );
        }
        // deletes waiting on the brake (Plenty Core 0.35.0, ENG-10: this phone's or the server's), each kind's line
        // and one answer that asks Go ahead or Keep them; never a question in the status the phone can't answer
        let held = talk_sync(p).map_or_else(Vec::new, |a| plenty_sync::brake::waiting(&a.client));
        if let Some(section) = talk_logic::pages::brake_section(&held) {
            page.sections.insert(1.min(page.sections.len()), section);
        }
        // things changed on two phones while one was offline (Plenty Core 0.35.0, K8): each one's line, and
        // Choose a version for the newest
        let clashes = talk_sync(p).map_or_else(Vec::new, |a| plenty_sync::clash::all(&a.client));
        if let Some(section) = talk_logic::pages::clash_section(&clashes) {
            page.sections.insert(1.min(page.sections.len()), section);
        }
        // no "Bring back" rows here (Declan, 28 Dec: one tap brought back every contact he'd deleted): bringing
        // things back is only in the recycle bin, one at a time or chosen, asked first for more than one
        // joining is by the server's code (scan) or a join link pasted (the page says both)
        return Some(page);
    }
    let keep = sync_keep(p)?;
    let st = keep.status();
    let o = s::OtherSync {
        app: flavour(p).name().into(),
        phone: true,
        folder: true,
        paired: keep
            .pairs(n)
            .into_iter()
            .map(|x| s::Paired {
                last: st.pair_sync.get(&x.id).copied().unwrap_or(0),
                problem: st.pair_problem.get(&x.id).cloned(),
                name: x.name,
            })
            .collect(),
        running: plenty_sync::phone::runner::running(&keep),
        folder_name: st.folder_name.clone(),
        lock: keep.lock().name().into(),
        folder_last: st.folder_sync,
        folder_problem: st.folder_problem.clone(),
        every: 15,
        now: n,
    };
    match id {
        ids::OTHER_SYNC => Some(s::other_sync(&o)),
        s::PHONE => Some(s::phone_sync(&o)),
        "pair" => Some(s::pair_page(flavour(p).name())),
        s::FOLDER => Some(s::folder_sync(&o)),
        _ => None,
    }
}

/// What this app sends (Standard §8.3): the kinds this app has, each on until turned off.
fn sends_kinds(p: &ShellPhone, k: &Kept) -> Vec<(String, String, bool)> {
    use talk::records::{CALLS, CONTACTS, MESSAGES};
    let f = flavour(p);
    let mut kinds = vec![(CONTACTS, w("talk_contacts"))];
    if f.calls() {
        kinds.push((CALLS, w("talk_call_history")));
    }
    if f.texting() {
        kinds.push((MESSAGES, w("talk_texts_kind")));
    }
    kinds
        .into_iter()
        .map(|(c, title)| (c.to_string(), title, talk_logic::sync::sends(k, c)))
        .collect()
}

/// A sync row on those pages; `done` gets the words to show.
fn sync_action(
    p: &'static ShellPhone,
    id: &str,
    row: usize,
    done: Box<dyn FnOnce(String) + Send>,
) -> bool {
    use plenty_shell::background::{schedule, When};
    match id {
        "sync_now" => {
            // the round starts now, on a thread; the page shows Syncing… from Core's state until it ends
            let _ = plenty_shell::sync_job::run_now(p, plenty_sync::round::Why::SyncNow);
            done(w("plenty_connect_syncing"));
        }
        // the brake's question (Plenty Core 0.35.0, ENG-10): Core's red dialog for the first kind waiting, Go ahead
        // or Keep them (Back is Keep them, the safe choice)
        talk_logic::pages::CLASH_OPEN => {
            std::thread::spawn(move || {
                open_newest_clash(p);
                done(String::new());
            });
        }
        talk_logic::pages::BRAKE_ANSWER => {
            std::thread::spawn(move || {
                if let Some((_, h)) = brake_first(p) {
                    let things = talk_logic::pages::brake_things(&h.c);
                    let (title, body, go, keep) = plenty_ui::brake::question(&h, &things);
                    let _ = slint::invoke_from_event_loop(move || {
                        crate::more::with_app(|w, _p, _s| {
                            crate::open_confirm(w, &title, &body, &go, &keep, true, |yes| {
                                let id = if yes { "brake_go" } else { "brake_keep" };
                                crate::more::with_app(|_w, p, _s| {
                                    let _ = p.shared_action(id, 0, crate::more::settings_done());
                                });
                            });
                        });
                    });
                }
                done(String::new());
            });
        }
        // Go ahead: that kind's deletes go through for the hour, here and on the server; a round sends them now
        "brake_go" => {
            std::thread::spawn(move || {
                if let Some((app, h)) = brake_first(p) {
                    if let Err(e) = plenty_sync::brake::go_ahead(&app.client, &h) {
                        p.log(&format!("brake: go ahead: {}", e.code));
                    }
                }
                let _ = plenty_shell::sync_job::run_now(p, plenty_sync::round::Why::SyncNow);
                done(w("plenty_connect_syncing"));
            });
        }
        // Keep them: every waiting delete of that kind comes back here (out of the mirror's bin, then into Android's
        // own lists) and the server keeps its copies; what came back is said
        "brake_keep" => {
            std::thread::spawn(move || {
                let mut said = String::new();
                if let Some((app, h)) = brake_first(p) {
                    match plenty_sync::brake::keep_them(&app.client, app.as_ref(), &h) {
                        Ok(n) => {
                            // back into Android's own lists now, then out of the recycle bin
                            let _ = write_contacts_now(p);
                            let unbinned = talk_logic::sync::unbin_kept(&kept(p));
                            p.log(&format!("brake: kept {n}, {unbinned} out of the bin"));
                            let things = talk_logic::pages::brake_things(&h.c);
                            said = plenty_ui::brake::kept(n, &things);
                        }
                        Err(e) => p.log(&format!("brake: keep them: {}", e.code)),
                    }
                }
                done(said);
            });
        }
        // Leave the server (Plenty Core 0.35.0): every phone of yours off the household, your data kept on the
        // server or deleted in 30 days
        "leave_keep" | "leave_delete" => {
            let delete = id == "leave_delete";
            std::thread::spawn(move || {
                let mut said = String::new();
                if let Some(app) = talk_sync(p) {
                    match app.client.leave_server(delete) {
                        Ok(_) => plenty_sync::round::SyncApp::left(app.as_ref()),
                        // only a server that answers and says no keeps the phone joined: its own words
                        Err(e) => {
                            p.log(&format!("leave: {}", e.code));
                            said = fill("plenty_connect_leave_failed", &[e.message.as_str()]);
                        }
                    }
                }
                let _ = plenty_shell::sync_job::ensure(p);
                done(said);
            });
        }
        "leave" | "leave_all" => {
            let all = id == "leave_all";
            std::thread::spawn(move || {
                if let Some(app) = talk_sync(p) {
                    let _ = app.client.leave(all);
                    plenty_sync::round::SyncApp::left(app.as_ref());
                }
                let _ = plenty_shell::sync_job::ensure(p);
                done(String::new());
            });
        }
        "held_remove" | "held_keep" => {
            let remove = id == "held_remove";
            std::thread::spawn(move || {
                let mut k = kept(p);
                let home = talk_sync(p).is_none_or(|a| a.home());
                let n = if remove {
                    talk_logic::sync::remove_held(&mut k, &Hook(p), home)
                } else {
                    talk_logic::sync::keep_held(&mut k, now())
                };
                p.log(&format!(
                    "sync: held deletes {} ({n})",
                    if remove { "removed" } else { "kept" }
                ));
                // kept ones go up again now; either way the status is put right by a round
                let _ = plenty_shell::sync_job::run_now(p, plenty_sync::round::Why::SyncNow);
                done(String::new());
            });
        }
        // the contacts card (0.25.0): Allow asks Android (or opens App info, where Android won't ask again), and
        // once allowed what waited goes in at once and the page says how many
        talk_logic::pages::CONTACTS_ALLOW => {
            // "Adding…" from now, so the page drawn on coming back from Android's question never shows the old card
            ADDING.store(true, std::sync::atomic::Ordering::SeqCst);
            let need = plenty_shell::permission::Need::Contacts;
            plenty_shell::permission::fix(p, need, move |yes| {
                std::thread::spawn(move || {
                    let words = if yes {
                        write_contacts_now(p)
                    } else {
                        ADDING.store(false, std::sync::atomic::Ordering::SeqCst);
                        String::new()
                    };
                    done(words);
                });
            });
        }
        talk_logic::pages::CONTACTS_TRY_AGAIN => {
            ADDING.store(true, std::sync::atomic::Ordering::SeqCst);
            std::thread::spawn(move || done(write_contacts_now(p)));
        }
        "phone_sync_now" | "folder_sync_now" => {
            std::thread::spawn(move || {
                let ran = other_sync_here(p, plenty_sync::phone::runner::NOW_MS, true);
                done(ran.problem.unwrap_or_default());
            });
        }
        "choose_folder" => {
            let _ = plenty_shell::files::pick(p, &plenty_shell::files::Pick::Folder, move |got| {
                if let (Some(tree), Some(keep)) = (got, sync_keep(p)) {
                    let name = tree.rsplit("%3A").next().unwrap_or("").replace("%2F", "/");
                    keep.set_folder(Some(&tree), Some(&name));
                    let _ = schedule(p, talk_logic::sync::OTHER_JOB, When::Every(15), true);
                    let _ = schedule(p, talk_logic::sync::OTHER_JOB, When::Once(1), true);
                }
                done(String::new());
            });
        }
        "folder_stop" => {
            if let Some(keep) = sync_keep(p) {
                keep.set_folder(None, None);
            }
            done(String::new());
        }
        "unpair" => {
            if let Some(keep) = sync_keep(p) {
                if let Some(x) = keep.pairs(now()).into_iter().nth(row) {
                    keep.remove_pair(&x.id, true, now());
                }
            }
            done(String::new());
        }
        _ => return false,
    }
    true
}

fn background_hook(job: &str, p: &ShellPhone) -> bool {
    if job.starts_with(talk_logic::sync::OTHER_JOB) {
        let _ = other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        return true;
    }
    if job.starts_with(talk_logic::sync::JOB) {
        // 0.22.0's own sync job: Core's repeat (plenty.sync) takes over, so it's stopped, and this once runs the round
        let _ = plenty_shell::background::cancel(p, &format!("{}_every", talk_logic::sync::JOB));
        let _ = plenty_shell::sync_job::ensure(p);
        let _ = plenty_shell::sync_job::run_job(p);
    }
    // Scan's reading models, once on Wi-Fi (T18): a notice when they're ready, or the problem
    if job == talk_logic::card_scan::JOB {
        let said = match fetch_scan_models_now(p) {
            Ok(()) => w("talk_scan_ready"),
            Err(e) => e,
        };
        let _ = plenty_shell::notify::channel(p, SCAN_CHANNEL, &w("talk_scan_card"), false);
        let _ = plenty_shell::notify::show_notice(
            p,
            &plenty_shell::notify::Notice {
                id: SCAN_NOTE,
                channel: SCAN_CHANNEL.into(),
                title: w("talk_scan_card"),
                text: said,
                ..plenty_shell::notify::Notice::default()
            },
        );
        return true;
    }
    crate::backups::when_due(p);
    true
}

/// Scan's "ready" notice number and channel (T18).
const SCAN_NOTE: i32 = 7_900_001;
const SCAN_CHANNEL: &str = "scan";

/// What new texts' notifications show on a locked phone (Plenty Core 0.33.0's lock-screen words): everything,
/// the app's name and "New message", or nothing.
fn lock_words(p: &ShellPhone, choice: &str) {
    let name = flavour(p).name();
    plenty_shell::lockscreen::set_lock_screen(plenty_shell::lockscreen::from_setting(
        choice,
        name,
        &w("talk_new_message"),
    ));
}

/// A new text's notification number: one for each sender, so a second text replaces the first.
pub(crate) fn text_note(address: &str) -> i32 {
    (talk::colour::java_hash(address) & 0x3fff_ffff) | 1
}

/// A texts' extras setting (`plenty_message_extras`) as text.
fn extras_text(k: &Kept, key: &str) -> String {
    match k.get(talk::settings::MESSAGE_EXTRAS, key) {
        Some(serde_json::Value::String(s)) => s,
        Some(v) => v.to_string(),
        None => String::new(),
    }
}

/// Marks a conversation's texts and picture messages from `address` as read in Android's store.
fn mark_read(p: &ShellPhone, address: &str) {
    let Some(thread) = texting::thread(p, &[address.to_string()]) else {
        return;
    };
    let th = thread.to_string();
    let mut v = Map::new();
    v.insert("read".into(), json!(1));
    v.insert("seen".into(), json!(1));
    let _ = rows::update(p, "content://sms", &v, "thread_id = ? AND read = 0", &[&th]);
    let _ = rows::update(p, "content://mms", &v, "thread_id = ? AND read = 0", &[&th]);
}

/// A notification's button: the missed-call notification's Call back and Text, and a new text's Reply (the words
/// typed come after the id, on a new line), Copy the code and Mark as read.
fn notification_hook(action: &str, note: i32, p: &ShellPhone) {
    // It's been a while's Later: a day from now (0.24.7)
    if let Some(digits) = action.strip_prefix("checkin_later:") {
        let _ = plenty_shell::notify::cancel(p, note);
        let mut k = kept(p);
        if talk_logic::checkin::later(&mut k, digits, now()) {
            let _ = k.save();
        }
        plan_texts(p, &talk_logic::scheduled::plan(&k));
        return;
    }
    if let Some(rest) = action.strip_prefix("reply:") {
        let (to, words) = rest.split_once('\n').unwrap_or((rest, ""));
        let words = words.trim();
        mark_read(p, to);
        if words.is_empty() {
            let _ = plenty_shell::notify::cancel(p, note);
        } else if send(p, to, words) {
            replied(p, note, to, words);
        } else {
            p.log("reply: the text couldn't be sent");
            let _ = plenty_shell::notify::cancel(p, note);
        }
        return;
    }
    if let Some(row) = action.strip_prefix("delete:") {
        // a sender that can't be answered: the text goes (Fossify's Delete)
        let _ = plenty_shell::notify::cancel(p, note);
        if row.starts_with("content://") && rows::delete(p, row, "", &[]).is_none() {
            p.log("texts: one couldn't be deleted");
        }
        return;
    }
    if let Some(code) = action.strip_prefix("code:") {
        let _ = plenty_shell::crash::copy_details(p, &w("talk_code"), code);
        return;
    }
    if let Some(from) = action.strip_prefix("read:") {
        // the notice goes at once, then the conversation is marked read (Fossify's order)
        let _ = plenty_shell::notify::cancel(p, note);
        mark_read(p, from);
        return;
    }
    // Call back later (T9, 0.25.6): the missed-call notice's Later (an hour from now; the app's menu has the other
    // times), and the reminder's Call and Snooze
    if let Some(n) = action.strip_prefix(talk_logic::call_later::PREFIX) {
        let _ = plenty_shell::notify::cancel(p, note);
        telecom::missed_seen(p);
        let mut k = kept(p);
        let at = now() + 60 * 60_000;
        let l = talk_logic::call_later::Later {
            number: n.to_string(),
            name: contact_of(p, n).map(|c| c.name).unwrap_or_default(),
            missed: now(),
            at,
        };
        if talk_logic::call_later::set(&mut k, &l) && k.save().is_ok() {
            plan_call_backs(p, &k);
        }
        return;
    }
    // Birthdays that help (X12): the day's Call, and Text with the greeting ready to change
    if let Some(n) = action.strip_prefix("bday_call:") {
        let _ = plenty_shell::notify::cancel(p, note);
        if !telecom::place_call(p, &talk::numbers::dialable(n), "") {
            p.log("birthdays: the call couldn't be placed");
        }
        return;
    }
    if let Some(n) = action.strip_prefix("later_call:") {
        let _ = plenty_shell::notify::cancel(p, note);
        let mut k = kept(p);
        if talk_logic::call_later::done(&mut k, n, now()) && k.save().is_ok() {
            plan_call_backs(p, &k);
        }
        if !telecom::place_call(p, &talk::numbers::dialable(n), "") {
            p.log("call back later: the call couldn't be placed");
        }
        return;
    }
    if let Some(n) = action.strip_prefix("later_snooze:") {
        let _ = plenty_shell::notify::cancel(p, note);
        let mut k = kept(p);
        if talk_logic::call_later::snooze(&mut k, n, now()) && k.save().is_ok() {
            plan_call_backs(p, &k);
        }
        return;
    }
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
    // Resume: a new intent (a link, a notification, words shared while the app was open) comes before it
    let listened = slint::android::init_with_event_listener(app, |e| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        match e {
            PollEvent::Main(MainEvent::Resume { .. }) => {
                IN_FRONT.store(true, std::sync::atomic::Ordering::SeqCst);
                crate::resumed();
            }
            // TALK-03's live channel stops once the app is in the back
            PollEvent::Main(MainEvent::Pause) => {
                IN_FRONT.store(false, std::sync::atomic::Ordering::SeqCst);
            }
            _ => {}
        }
    });
    if listened.is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    // a new window (a warm start too): what follows waits for its own first frame
    crate::frame::new_window();
    // Core's round gets Talk's data once; its repeat follows the kept choice (15 minutes). 0.22.0's own job stops.
    // None of it is needed for the first screen, so it waits until that's drawn (Core 0.34.4's after_first_frame;
    // Core makes the data from the sync hook if a round needs it sooner).
    crate::frame::after(move || {
        if let Some(app) = sync_app(phone) {
            plenty_shell::sync_job::register(app.clone());
            let _ = plenty_shell::background::cancel(
                phone,
                &format!("{}_every", talk_logic::sync::JOB),
            );
            let _ = plenty_shell::sync_job::ensure(phone);
            // joined, but the first round never finished (swiped away while joining, no signal): it runs now
            if plenty_sync::round::first_pull_due(app.as_ref()) {
                let _ = plenty_shell::sync_job::run_now(phone, plenty_sync::round::Why::Opened);
            }
        }
    });
    let opened = opening(phone);
    if let Ok(win) = TalkWindow::new() {
        crate::run(&win, Rc::new(Android(phone)), opened);
        let _ = slint::ComponentHandle::run(&win);
    }
}

/// Where the app was asked to open (`crate::go_to`): a notification's place, a `plentyconnect://join` link (the
/// server's QR code, opened by the camera, or a link tapped), a `tel:` link (Android's dialling, another app's call
/// button), an `sms:`/`smsto:`/`mms:`/`mmsto:` link (another app's text button), or words shared to the app.
fn opening(p: &ShellPhone) -> Option<String> {
    use plenty_shell::widget::{opened_at, opened_link, opened_text};
    if let Some(at) = opened_at(p, &[]) {
        // It's been a while's Call or Message: its notice goes, then the dialpad or the conversation
        if let Some((digits, place)) = at.strip_prefix("checkin:").and_then(|r| r.split_once('|')) {
            let _ = plenty_shell::notify::cancel(p, checkin_note(digits));
            return Some(place.to_string());
        }
        return Some(at);
    }
    if let Some(l) = opened_link(p, "plentyconnect") {
        return Some(format!("{}{l}", crate::JOIN_PLACE));
    }
    if let Some(l) = opened_link(p, "tel") {
        return Some(format!("dial:{}", talk_logic::rows::link_parts(&l).0));
    }
    for scheme in ["smsto", "sms", "mmsto", "mms"] {
        if let Some(l) = opened_link(p, scheme) {
            let (number, body) = talk_logic::rows::link_parts(&l);
            return Some(format!("text:{number}\n{body}"));
        }
    }
    if let Some((uri, kind)) = plenty_shell::widget::opened_stream(p) {
        if kind.starts_with("image/") {
            return Some(format!("share_picture:{uri}"));
        }
    }
    opened_text(p).map(|t| format!("share:{t}"))
}

/// Sets every scheduled text as a quiet reminder (nothing shows; the hook below sends it), and every "It's been a
/// while" this phone reminds of (0.24.7). Each kind replaces only its own (Plenty Core 0.34.7's `plan_kind`, by the
/// reminder id's start), so neither wipes the other.
pub(crate) fn plan_texts(p: &ShellPhone, plan: &[(String, i64)]) {
    let texts: Vec<plenty_shell::remind::Reminder> = plan
        .iter()
        .map(|(id, at)| {
            let mut r = plenty_shell::remind::Reminder::new(id, *at, 0);
            r.channel = plenty_shell::remind::QUIET.into();
            r
        })
        .collect();
    let kind = talk_logic::scheduled::PREFIX;
    if plenty_shell::remind::plan_kind(p, kind, &texts).is_err() {
        p.log("scheduled texts: couldn't be set");
    }
    let checkins = checkin_reminders(p);
    if plenty_shell::remind::plan_kind(p, talk_logic::checkin::REMINDER, &checkins).is_err() {
        p.log("checkin: couldn't be set");
    }
    let reminders = text_reminders(p);
    let kind = talk_logic::texting::REMIND_PREFIX;
    if plenty_shell::remind::plan_kind(p, kind, &reminders).is_err() {
        p.log("text reminders: couldn't be set");
    }
}

/// The channel reminders about texts show on (T8, 0.25.1).
const REMIND_CHANNEL: &str = "talk_remind";

/// Every "Remind me about this" still to come: a notification at its time, with the text's words, that opens the
/// conversation.
fn text_reminders(p: &ShellPhone) -> Vec<plenty_shell::remind::Reminder> {
    let k = kept(p);
    let all = talk_logic::texting::reminders(&k, now());
    if all.is_empty() {
        return Vec::new();
    }
    let _ = plenty_shell::notify::channel(p, REMIND_CHANNEL, &w("talk_remind_channel"), true);
    all.into_iter()
        .map(|r| {
            let note = talk_logic::texting::reminder_note(&r.id);
            let mut x = plenty_shell::remind::Reminder::new(&r.id, r.at, note);
            x.channel = REMIND_CHANNEL.into();
            x.title = fill("talk_remind_title", &[&talk::numbers::format_au(&r.number)]);
            x.text = r.body.chars().take(300).collect();
            x.open = format!("text:{}", r.number);
            x
        })
        .collect()
}

/// The channel the check-in reminders show on.
const CHECKIN_CHANNEL: &str = "talk_checkin";

/// The newest call or text with someone by their last nine digits (0 for none): this phone's call log and texts.
fn last_touch(p: &ShellPhone, digits: &str) -> i64 {
    if digits.is_empty() {
        return 0;
    }
    let like = format!("%{digits}");
    let newest = |uri: &str, column: &str, when: &str| {
        let q = Query::new(uri)
            .columns(&[when])
            .filter(&format!("{column} LIKE ?"), &[like.as_str()])
            .order(&format!("{when} DESC"))
            .max(1);
        rows::query(p, &q)
            .and_then(|r| {
                r.first().and_then(|r| r.get(when)).and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|t| t.parse().ok()))
                })
            })
            .unwrap_or(0)
    };
    newest("content://call_log/calls", "number", "date").max(newest(
        plenty_shell::texting::address::SMS,
        "address",
        "date",
    ))
}

/// "It's been a while. Check in on Mum", with Call, Message and Later, for each check-in this phone reminds of.
fn checkin_reminders(p: &ShellPhone) -> Vec<plenty_shell::remind::Reminder> {
    let mut k = kept(p);
    let me = talk_logic::checkin::me(&mut k, now());
    let zone = plenty_shell::zone::PhoneZone::new(p);
    let offset = |x: i64| zone.offset(x);
    let plan = talk_logic::checkin::plan(&k, &me, &|d| last_touch(p, d), &offset);
    if plan.is_empty() {
        return Vec::new();
    }
    let _ = plenty_shell::notify::channel(p, CHECKIN_CHANNEL, &w("talk_checkin_channel"), true);
    let f = flavour(p);
    plan.into_iter()
        .filter_map(|(id, at, digits)| {
            let c = talk_logic::checkin::of(&k, &digits)?;
            let mut r = plenty_shell::remind::Reminder::new(&id, at, checkin_note(&digits));
            r.channel = CHECKIN_CHANNEL.into();
            r.title = w("talk_checkin");
            r.text = fill("talk_checkin_text", &[&c.name]);
            if f.calls() {
                r.buttons.push(plenty_shell::remind::Button::opens(
                    &format!("checkin_call:{digits}"),
                    &w("talk_call"),
                    &format!("checkin:{digits}|dial:{}", checkin_number(p, &digits)),
                ));
            }
            if f.texting() {
                r.buttons.push(plenty_shell::remind::Button::opens(
                    &format!("checkin_text:{digits}"),
                    &w("talk_checkin_message"),
                    &format!("checkin:{digits}|text:{}", checkin_number(p, &digits)),
                ));
            }
            r.buttons.push(plenty_shell::remind::Button::new(
                &format!("checkin_later:{digits}"),
                &w("talk_checkin_later"),
            ));
            Some(r)
        })
        .collect()
}

/// A check-in's notification number (one per person, apart from the app's others).
/// Call back later (T9, 0.25.6): every call back still to make as a reminder, each its own notice with Call and
/// Snooze; the ones made or taken away go from the plan.
fn plan_call_backs(p: &ShellPhone, k: &Kept) {
    use talk_logic::call_later as cl;
    let zone = plenty_shell::zone::PhoneZone::new(p);
    let offset = |x: i64| zone.offset(x);
    let calls = flavour(p).calls();
    let all: Vec<plenty_shell::remind::Reminder> = cl::all(k)
        .into_iter()
        .map(|l| {
            let digits = talk::numbers::digits(&l.number);
            let mut r = plenty_shell::remind::Reminder::new(
                &l.reminder_id(),
                l.at,
                call_later_note(&digits),
            );
            let (title, text) = cl::words(&l, offset);
            r.channel = CALL_LATER_CHANNEL.into();
            r.title = title;
            r.text = text;
            r.open = "calls".into();
            if calls {
                r.buttons.push(plenty_shell::remind::Button::new(
                    &format!("later_call:{}", l.number),
                    &w("talk_call"),
                ));
            }
            r.buttons.push(plenty_shell::remind::Button::new(
                &format!("later_snooze:{}", l.number),
                &w("talk_later_snooze"),
            ));
            r
        })
        .collect();
    if !all.is_empty() {
        let _ =
            plenty_shell::notify::channel(p, CALL_LATER_CHANNEL, &w("talk_later_channel"), true);
    }
    if plenty_shell::remind::plan_kind(p, cl::PREFIX, &all).is_err() {
        p.log("call back later: couldn't be set");
    }
}

/// Downloads Scan's reading models now (T18).
fn fetch_scan_models_now(p: &ShellPhone) -> Result<(), String> {
    let files = p.files().ok_or_else(|| w("talk_scan_download_failed"))?;
    let free = plenty_shell::media::free_space(p).unwrap_or(u64::MAX);
    let http = plenty_sync::http::UreqHttp::new();
    let stop = std::sync::atomic::AtomicBool::new(false);
    talk_logic::card_scan::download(&http, &files, free, &stop)
}

/// A card's photo read on this phone (T18): its lines. Models that fail the reader's own check are deleted, so the
/// next Scan asks for them again; the photo is never kept.
fn read_card_photo(p: &ShellPhone, bytes: &[u8]) -> Result<String, String> {
    let files = p.files().ok_or_else(|| w("talk_scan_cant_read"))?;
    let reader = match plenty_ocr::TextReader::from_folder(&talk_logic::card_scan::folder(&files)) {
        Ok(r) => r,
        Err(_) => {
            talk_logic::card_scan::forget(&files);
            return Err(w("talk_scan_download_damaged"));
        }
    };
    let picture = plenty_ui::picture::decode(
        bytes,
        &plenty_ui::picture::Read {
            max_side: plenty_ocr::MAX_SIDE,
            upright: true,
        },
    )
    .map_err(|_| w("talk_scan_cant_read"))?;
    reader
        .read_rgba(
            &picture.to_rgba(),
            picture.width,
            picture.height,
            plenty_ocr::Layout::Blocks,
        )
        .map_err(|_| w("talk_scan_cant_read"))
}

/// Birthday reminders' channel (X12).
const BIRTHDAY_CHANNEL: &str = "birthdays";

/// A birthday reminder's notice number, from its id.
fn birthday_note(id: &str) -> i32 {
    let sum = id
        .bytes()
        .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b)));
    9_000_000 + i32::try_from(sum % 900_000).unwrap_or(0)
}

/// Call back later's notices' channel.
const CALL_LATER_CHANNEL: &str = "call_later";

/// A call back's notice number, from the number's digits.
fn call_later_note(digits: &str) -> i32 {
    let n: i64 = digits.parse().unwrap_or(0);
    8_000_000 + i32::try_from(n.rem_euclid(1_000_000)).unwrap_or(0)
}

fn checkin_note(digits: &str) -> i32 {
    let n: i64 = digits.parse().unwrap_or(0);
    7_000_000 + i32::try_from(n.rem_euclid(1_000_000)).unwrap_or(0)
}

/// The number to call or text for someone by their digits: the one in the contacts, else the digits.
fn checkin_number(p: &ShellPhone, digits: &str) -> String {
    let like = format!("%{digits}");
    let q = Query::new("content://com.android.contacts/data/phones")
        .columns(&["data1"])
        .filter("data1 LIKE ?", &[like.as_str()])
        .max(5);
    rows::query(p, &q)
        .unwrap_or_default()
        .iter()
        .filter_map(|r| r.get("data1").and_then(serde_json::Value::as_str))
        .find(|n| talk::numbers::digits(n) == digits)
        .map_or_else(|| digits.to_string(), str::to_string)
}

/// A check-in's reminder showed: the clock starts again, or, when they've been in touch since it was planned, it's
/// taken away again. The next ones planned.
fn checkin_shown(p: &ShellPhone, digits: &str) {
    let mut k = kept(p);
    // set again on another phone meanwhile: that one reminds now, so this one's notice goes
    let me = talk_logic::checkin::me(&mut k, now());
    let Some(c) = talk_logic::checkin::of(&k, digits).filter(|c| c.by == me) else {
        let _ = plenty_shell::notify::cancel(p, checkin_note(digits));
        plan_texts(p, &talk_logic::scheduled::plan(&k));
        return;
    };
    let zone = plenty_shell::zone::PhoneZone::new(p);
    let offset = |x: i64| zone.offset(x);
    let touch = last_touch(p, digits);
    if !talk_logic::checkin::is_due(&c, touch, now(), &offset) {
        let _ = plenty_shell::notify::cancel(p, checkin_note(digits));
        p.log("checkin: in touch since, not shown");
    } else {
        talk_logic::checkin::reminded(&mut k, digits, now());
        let _ = k.save();
        p.log("checkin: reminded");
    }
    plan_texts(p, &talk_logic::scheduled::plan(&k));
}

/// A scheduled text came due (or came due while the phone was off): it's sent, as 0.20.4 sent it.
fn reminder_hook(e: &plenty_shell::remind::Event, p: &ShellPhone) {
    use plenty_shell::remind::Event as R;
    let id = match e {
        R::Shown { id } | R::Late { id, .. } | R::Missed { id, .. } => id,
        _ => return,
    };
    if let Some(digits) = talk_logic::checkin::digits_of_reminder(id) {
        checkin_shown(p, digits);
        return;
    }
    // the "I'm OK" check's prompt or reminder (X13): shown only while today's is still unanswered; one that came due
    // while the phone was off still shows when it starts, until that day's check-by time (never late after it)
    if let Some(nudge) = talk_logic::ok_check::nudge_of(id) {
        let late = match e {
            R::Late { at, .. } | R::Missed { at, .. } => Some(*at),
            _ => None,
        };
        let due = late.is_none_or(|at| {
            let off = plenty_shell::zone::PhoneZone::new(p).offset(now());
            talk_logic::ok_check::late_still_due(&kept(p), at, now(), off)
        });
        if due {
            ok_check_due(p, nudge);
        } else {
            plan_ok_check(p, &mut kept(p));
        }
        return;
    }
    let Some(sid) = talk_logic::scheduled::id_of(id) else {
        return;
    };
    let mut k = kept(p);
    let Some(text) = talk_logic::scheduled::take(&mut k, sid) else {
        return;
    };
    // out of the file first, so it's never sent twice
    if k.save().is_err() {
        p.log("scheduled texts: couldn't be kept");
        return;
    }
    let sent = text
        .numbers
        .iter()
        .filter(|n| send(p, n, &text.body))
        .count();
    p.log(&format!(
        "scheduled texts: sent to {sent} of {}",
        text.numbers.len()
    ));
}

/// The contact groups the person with this number is in (for a group's message sound).
fn groups_of(p: &ShellPhone, number: &str) -> Vec<String> {
    let n = talk::numbers::dialable(number)
        .replace('+', "%2B")
        .replace('#', "%23");
    if n.is_empty() {
        return Vec::new();
    }
    let q = Query::new(&format!("content://com.android.contacts/phone_lookup/{n}"))
        .columns(&["_id"])
        .max(5);
    let ids: Vec<String> = rows::query(p, &q)
        .unwrap_or_default()
        .iter()
        .filter_map(|r| {
            r.get("_id")
                .map(|v| v.to_string().trim_matches('"').to_string())
        })
        .collect();
    if ids.is_empty() {
        return Vec::new();
    }
    let groups = rows::query(p, &talk_logic::rows::groups_query())
        .map(|r| talk_logic::rows::groups_from_rows(&r))
        .unwrap_or_default();
    let mut out = Vec::new();
    for id in ids {
        let q = Query::new(talk_logic::rows::DATA)
            .columns(&["data1"])
            .filter(
                "contact_id = ? AND mimetype = ?",
                &[id.as_str(), talk_logic::rows::mime::GROUP],
            )
            .max(50);
        for r in rows::query(p, &q).unwrap_or_default() {
            let gid = r
                .get("data1")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0);
            if let Some(name) = groups.get(&gid) {
                out.push(name.clone());
            }
        }
    }
    out
}

/// The channel a text from this number shows on: a person's or group's own sound (one channel per sound, as
/// 0.20.4), else Messages' usual one.
fn text_channel(p: &ShellPhone, k: &Kept, number: &str) -> String {
    let usual = "fossify_messages";
    let sounds = match k.get(talk::settings::MESSAGE_EXTRAS, "sounds") {
        Some(serde_json::Value::String(t)) => t,
        _ => String::new(),
    };
    let groups = if sounds.contains("\"g:") {
        groups_of(p, number)
    } else {
        Vec::new()
    };
    if let Some(sound) = talk::extras::sound_for(&sounds, number, &groups) {
        let id = talk::extras::sound_channel(&sound);
        let ch = plenty_shell::notify::Channel::new(
            &id,
            &sound.label,
            plenty_shell::notify::Importance::High,
        );
        if plenty_shell::notify::make_channel_with_sound(p, &ch, sound.uri.as_deref().unwrap_or(""))
            .is_ok()
        {
            return id;
        }
    }
    let _ = plenty_shell::notify::channel(p, usual, &w("talk_messages"), true);
    usual.into()
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: plenty_shell::family::core_door,
    notification: notification_hook,
    widget: widget_hook,
    reminder: reminder_hook,
    telecom: telecom_hook,
    sync: sync_app,
}

// TALK-03, Ring a phone and I'm OK (0.25.4): the phone's side. Talk only; nothing until the server's hello lists
// household messages (Plenty Connect 0.36.1). Each sync round fetches what waits (a push ping starts a round), and
// while the app is in front Plenty Connect's live channel brings a ring or a question at once. Every message taken
// is acked, so the server lets it go.

/// One household fetch at a time (a round, the live channel and a switch can each start one).
static HOUSEHOLD: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// The app's screen is in front (Android's resume and pause).
static IN_FRONT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The app shows over the lock screen (the call screen), so the phone may be locked.
static OVER_LOCK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The live channel's thread is running.
static LISTENING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The ring's id with the shell's ringing service.
const HOUSEHOLD_RING: &str = "talk_household_ring";
/// The questions' and answers' notification channel.
const HOUSEHOLD_CHANNEL: &str = "household_messages";
/// The ring's channel (high, through Do Not Disturb, shown in full on the lock screen).
const HOUSEHOLD_RING_CHANNEL: &str = "household_ring";

/// A ring, a question or an answer sent through Plenty Connect: the server's answer, or its refusal.
fn household_send(p: &ShellPhone, body: &serde_json::Value) -> crate::HouseholdAnswer {
    let failed = || (String::new(), w("talk_hm_failed"));
    let c = client(p).filter(|c| c.is_joined()).ok_or_else(failed)?;
    let reply = c
        .call("POST", talk_logic::ring::path::MESSAGES, Some(body))
        .map_err(|e| (e.code, e.message))?;
    // I'm OK sent: its question's notification goes
    if let Some(re) = body.get("re").and_then(serde_json::Value::as_str) {
        let _ = plenty_shell::notify::cancel(p, ask_note(re));
    }
    Ok(reply)
}

/// This phone's choices sent when they changed, the household fetched, and what waits taken and acked.
/// What an emptied bin still has to forget on Plenty Connect (`POST /api/v1/mine/deleted/forget`, Connect 0.36.2's
/// `delete-forget`): 500 at a time. One the server hasn't heard deleted yet waits for the next round; one it says
/// isn't this person's to forget is let go. A part refused as a whole is tried one by one, so one can't hold the rest.
fn forget_round(p: &ShellPhone, c: &plenty_sync::Client) {
    use talk_logic::bin;
    if !c.is_joined() || !c.heard_feature(bin::FORGET_FEATURE) {
        return;
    }
    let k = kept(p);
    let mut sent = 0;
    for _ in 0..10 {
        let part = bin::forget_queue(&k, now(), 500);
        if part.is_empty() {
            break;
        }
        let keys: Vec<String> = part.iter().map(|x| x.0.clone()).collect();
        match c.call("POST", bin::FORGET_PATH, Some(&bin::forget_body(&part))) {
            Ok(_) => {
                bin::forgotten(&k, &keys);
                sent += part.len();
                continue;
            }
            Err(e) if e.code == "unreachable" => break,
            Err(_) => {}
        }
        // one by one: what goes, goes; "not deleted yet" waits; the rest is let go
        let mut waits = 0;
        for one in part.chunks(1) {
            match c.call("POST", bin::FORGET_PATH, Some(&bin::forget_body(one))) {
                Ok(_) => sent += 1,
                Err(e) if e.code == "not-deleted" || e.code == "unreachable" => {
                    waits += 1;
                    continue;
                }
                Err(_) => {}
            }
            let key: Vec<String> = one.iter().map(|x| x.0.clone()).collect();
            bin::forgotten(&k, &key);
        }
        if waits > 0 {
            break;
        }
    }
    if sent > 0 {
        p.log(&format!("bin: {sent} forgotten on the server"));
    }
}

fn household_round(p: &ShellPhone) {
    if flavour(p) != Flavour::Talk {
        return;
    }
    let Some(c) = client(p) else {
        return;
    };
    let Ok(_one) = HOUSEHOLD.lock() else {
        return;
    };
    let mut k = kept(p);
    // a server updated after this phone joined: its hello is asked again at most every six hours, as only an opening
    // round says hello
    let joined = c.is_joined();
    if joined
        && !c.heard_feature(talk_logic::ring::FEATURE)
        && talk_logic::ring::hello_due(&k, now())
    {
        talk_logic::ring::hello_asked(&mut k, now());
        let _ = k.save();
        if let Err(e) = c.hello() {
            p.log(&format!("household: hello {}", e.code));
        }
    }
    let on = joined && c.heard_feature(talk_logic::ring::FEATURE);
    if talk_logic::ring::set_offered(&mut k, on) {
        let _ = k.save();
    }
    if !on {
        // no household messages on the server: no daily check either
        if talk_logic::ok_check::set_offered(&mut k, false) {
            let _ = k.save();
            plan_ok_check(p, &mut k);
        }
        return;
    }
    if let Some(body) = talk_logic::ring::put_body(&k) {
        match c.call("PUT", talk_logic::ring::path::MINE, Some(&body)) {
            Ok(_) => talk_logic::ring::put_done(&mut k),
            Err(e) => p.log(&format!("household: the choices weren't sent: {}", e.code)),
        }
    }
    match c.call("GET", talk_logic::ring::path::MINE, None) {
        Ok(v) => talk_logic::ring::took_mine(&mut k, &v, &c.person_id().unwrap_or_default()),
        Err(e) => p.log(&format!("household: {}", e.code)),
    }
    let _ = k.save();
    ok_check_round(p, &c);
    // the fetch says what this phone understands (Plenty Connect 0.36.4): a ring from the person's own phones,
    // "hasn't answered their I'm OK check", and its own daily check
    // `ok-check` only while Talk can show the check's notices (Connect asks otherwise)
    let fetch = talk_logic::ring::path::fetch(ok_check_can_show(p));
    match c.call("GET", &fetch, None) {
        Ok(v) => take_household(p, &c, &v),
        Err(e) => p.log(&format!("household: messages {}", e.code)),
    }
}

/// The phone's time zone by name ("Australia/Melbourne").
fn zone_name(p: &ShellPhone) -> String {
    plenty_shell::zone::PhoneZone::new(p).id()
}

/// The "I'm OK" check (X13, 0.25.7): what changed here sent with the phone's zone (or the zone alone after travel),
/// the person's check fetched, and its daily reminder planned again.
fn ok_check_round(p: &ShellPhone, c: &plenty_sync::Client) {
    use talk_logic::ok_check;
    let mut k = kept(p);
    let on = c.heard_feature(ok_check::FEATURE);
    if ok_check::set_offered(&mut k, on) {
        let _ = k.save();
    }
    if !on {
        plan_ok_check(p, &mut k);
        return;
    }
    let zone = zone_name(p);
    if let Some(body) = ok_check::put_body(&k, &zone) {
        match c.call("PUT", ok_check::path::MINE, Some(&body)) {
            Ok(_) => ok_check::put_done(&mut k, &zone),
            // refused (a zone the server doesn't know, someone who left): the fetch below says what's kept
            Err(e) => {
                p.log(&format!("ok check: not sent: {}", e.code));
                if e.code != "unreachable" {
                    ok_check::put_done(&mut k, &zone);
                }
            }
        }
    }
    match c.call("GET", ok_check::path::MINE, None) {
        Ok(v) => ok_check::took(&mut k, &v),
        Err(e) => p.log(&format!("ok check: {}", e.code)),
    }
    let _ = k.save();
    plan_ok_check(p, &mut k);
}

/// The check's reminders' channel.
const OK_CHECK_CHANNEL: &str = "talk_ok_check";

/// Whether Talk can show the check's prompts on the minute: its notifications on (and the check's channel not
/// blocked), and Android's Alarms and reminders allowed.
fn ok_check_can_show(p: &ShellPhone) -> bool {
    plenty_shell::notify::allowed(p)
        && !plenty_shell::notify::channel_blocked(p, OK_CHECK_CHANNEL)
        && plenty_shell::remind::exact_allowed(p)
}

/// The day's prompt (2 hours before the check-by time, or straight away under 2 hours away) and reminder (1 hour
/// before), and tomorrow's, planned quietly: when one comes due, [`ok_check_due`] asks the server first and shows it
/// only while today's check is still unanswered. None while the check is off.
fn plan_ok_check(p: &ShellPhone, k: &mut Kept) {
    use talk_logic::ok_check;
    let zone = plenty_shell::zone::PhoneZone::new(p);
    // notices Talk can't show are left to the Plenty Connect app (this phone's fetch leaves out `ok-check`)
    let planned = if ok_check_can_show(p) {
        ok_check::plan(k, now(), zone.offset(now()))
    } else {
        Vec::new()
    };
    let _ = k.save();
    let plan: Vec<plenty_shell::remind::Reminder> = planned
        .into_iter()
        .map(|x| {
            let mut r = plenty_shell::remind::Reminder::new(&x.id, x.at, 0);
            r.channel = plenty_shell::remind::QUIET.into();
            r
        })
        .collect();
    if plenty_shell::remind::plan_kind(p, ok_check::KIND, &plan).is_err() {
        p.log("ok check: the reminder couldn't be set");
    }
}

/// A prompt or reminder came due: the server is asked first (at most [`talk_logic::ok_check::ASK_FIRST_MS`]); it
/// shows unless today's check is already answered (in Plenty Connect, or on another phone) or off. A server that
/// can't be reached in time shows it: failing safe means reminding. Its I'm OK opens Talk, which Android shows only
/// once the phone is unlocked, and answers there; the reminder takes the prompt's place, so there's one notice.
fn ok_check_due(p: &ShellPhone, nudge: talk_logic::ok_check::Nudge) {
    use talk_logic::ok_check;
    let (tx, rx) = std::sync::mpsc::channel();
    if let Some(c) = client(p).filter(|c| c.is_joined()) {
        std::thread::spawn(move || {
            let _ = tx.send(c.call("GET", ok_check::path::MINE, None).ok());
        });
    }
    let wait = std::time::Duration::from_millis(ok_check::ASK_FIRST_MS);
    let fresh = rx.recv_timeout(wait).ok().flatten();
    let mut k = kept(p);
    if let Some(v) = &fresh {
        ok_check::took(&mut k, v);
    }
    if ok_check::still_due(fresh.as_ref()) {
        let _ = plenty_shell::notify::channel(p, OK_CHECK_CHANNEL, &w("talk_okc_channel"), true);
        let (title, text) = ok_check::words(&k, nudge);
        let mut r = plenty_shell::remind::Reminder::new(ok_check::SHOWN, now(), OK_CHECK_NOTE);
        r.channel = OK_CHECK_CHANNEL.into();
        r.title = title;
        r.text = text;
        r.open = ok_check::OPEN.into();
        r.buttons.push(plenty_shell::remind::Button::opens(
            "okc_ok",
            &w("talk_okc_ok"),
            ok_check::OPEN,
        ));
        if plenty_shell::remind::set(p, &r).is_err() {
            p.log("ok check: the notice couldn't be shown");
        }
    } else {
        p.log("ok check: answered already, not shown");
    }
    plan_ok_check(p, &mut k);
}

/// The check's reminder's notification number.
const OK_CHECK_NOTE: i32 = 7_700_001;

/// Today's check answered (`POST /api/v1/mine/ok-check/ok` with the phone's zone): its reminder goes, and
/// tomorrow's is planned.
fn ok_check_answer(p: &ShellPhone) -> bool {
    use talk_logic::ok_check;
    let Some(c) = client(p).filter(|c| c.is_joined()) else {
        return false;
    };
    let zone = zone_name(p);
    match c.call("POST", ok_check::path::OK, Some(&ok_check::ok_body(&zone))) {
        Ok(_) => {
            let mut k = kept(p);
            ok_check::answered(&mut k);
            let _ = k.save();
            let _ = plenty_shell::notify::cancel(p, OK_CHECK_NOTE);
            plan_ok_check(p, &mut k);
            true
        }
        Err(e) => {
            p.log(&format!("ok check: not answered: {}", e.code));
            false
        }
    }
}

/// A saved contact's number by the household name ("Sam Citizen", or "Sam" when only one contact starts so).
fn number_for_name(p: &ShellPhone, name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let numbers = |filter: &str, arg: &str| -> Vec<(String, String)> {
        let q = Query::new("content://com.android.contacts/data/phones")
            .columns(&["data1", "display_name"])
            .filter(filter, &[arg])
            .max(10);
        rows::query(p, &q)
            .unwrap_or_default()
            .iter()
            .filter_map(|r| {
                let n = r.get("data1")?.as_str()?.to_string();
                let who = r.get("display_name")?.as_str()?.to_string();
                Some((who, n))
            })
            .collect()
    };
    let exact = numbers("display_name = ?", name);
    if let Some((_, n)) = exact.first() {
        return Some(n.clone());
    }
    let first = numbers("display_name LIKE ?", &format!("{name} %"));
    let mut people: Vec<&String> = first.iter().map(|(who, _)| who).collect();
    people.dedup();
    if people.len() == 1 {
        first.first().map(|(_, n)| n.clone())
    } else {
        None
    }
}

/// "Sam hasn't answered their I'm OK check by 10:00 am", with Call and Text when Sam is a saved contact (each opens
/// Talk there); without one, a tap opens Talk.
fn ok_missed_note(p: &ShellPhone, id: &str, name: &str, by: &str) {
    let _ = plenty_shell::notify::channel(p, HOUSEHOLD_CHANNEL, &w("talk_hm_channel"), true);
    let note = 7_600_000 + (talk::colour::java_hash(id) & 0x3_ffff);
    let mut r = plenty_shell::remind::Reminder::new(&format!("okmissed:{id}"), now(), note);
    r.channel = HOUSEHOLD_CHANNEL.into();
    r.title = talk_logic::ring::missed_words(name, by, false);
    r.text = w("talk_ok_missed_text");
    let f = flavour(p);
    if let Some(n) = number_for_name(p, name) {
        if f.calls() {
            r.buttons.push(plenty_shell::remind::Button::opens(
                &format!("okmissed_call:{id}"),
                &w("talk_call"),
                &format!("dial:{n}"),
            ));
        }
        if f.texting() {
            r.buttons.push(plenty_shell::remind::Button::opens(
                &format!("okmissed_text:{id}"),
                &w("talk_checkin_message"),
                &format!("text:{n}"),
            ));
        }
    }
    // one notice for each (the others stay)
    if plenty_shell::remind::set(p, &r).is_err() {
        p.log("ok check: the missed notice couldn't be shown");
    }
}

/// What came (the fetch's or the live channel's answer): a ring rings, a question and an answer are told, and every
/// one is acked.
fn take_household(p: &ShellPhone, c: &plenty_sync::Client, v: &serde_json::Value) {
    use talk_logic::ring::{self, Does};
    let list = ring::incoming(v);
    if list.is_empty() {
        return;
    }
    let in_call = !telecom::calls(p).calls.is_empty();
    let mut k = kept(p);
    let (does, acks) = ring::take(&mut k, &list, in_call, now());
    let _ = k.save();
    if let Err(e) = c.call("POST", ring::path::ACK, Some(&ring::ack_body(&acks))) {
        p.log(&format!("household: not acked: {}", e.code));
    }
    p.log(&format!("household: took {}", acks.len()));
    for d in does {
        match d {
            Does::Ring(words) => ring_now(p, &words),
            Does::Ask(a) => household_note(
                p,
                ask_note(&a.id),
                &fill("talk_ok_asks_you", &[&a.name]),
                &w("talk_ok_open_to_answer"),
                &format!("{}{}", ring::OPEN_ASK, a.id),
            ),
            Does::Answered { name, at } => {
                let off = plenty_shell::zone::PhoneZone::new(p).offset(at);
                let words = fill("talk_ok_answered", &[&name, &crate::time_label(at, off)]);
                let note = 7_800_000 + (talk::colour::java_hash(&name) & 0x3_ffff);
                household_note(p, note, &words, &w("talk_household_messages"), "");
            }
            Does::Missed { id, name, by } => ok_missed_note(p, &id, &name, &by),
        }
    }
}

/// A question's notification number (one for each question).
fn ask_note(id: &str) -> i32 {
    7_500_000 + (talk::colour::java_hash(id) & 0x3_ffff)
}

/// A question or an answer told: a plain notification whose tap opens Talk (a question at its answer, which needs
/// the phone unlocked); never a button on the lock screen.
fn household_note(p: &ShellPhone, id: i32, title: &str, text: &str, open: &str) {
    let _ = plenty_shell::notify::channel(p, HOUSEHOLD_CHANNEL, &w("talk_hm_channel"), true);
    let note = plenty_shell::notify::Notice {
        id,
        channel: HOUSEHOLD_CHANNEL.into(),
        title: title.into(),
        text: text.into(),
        open: open.into(),
        ..plenty_shell::notify::Notice::default()
    };
    let _ = plenty_shell::notify::show_notice(p, &note);
}

/// The ring: the shell's ringing service on the alarm stream (through silent and Do Not Disturb), with Stop, for
/// 30 seconds.
fn ring_now(p: &ShellPhone, words: &str) {
    let channel =
        plenty_shell::notify::Channel::ringing(HOUSEHOLD_RING_CHANNEL, &w("talk_hm_ring_channel"));
    let _ = plenty_shell::notify::make_channel(p, &channel);
    let vibration = plenty_shell::alarm::Vibration::new(&[0, 800, 400], &[]).unwrap_or_default();
    let ring = plenty_shell::alarm::Ring {
        title: w("talk_ring_title"),
        text: words.to_string(),
        stop: w("talk_ring_stop"),
        channel: HOUSEHOLD_RING_CHANNEL.into(),
        stop_after_min: 1,
        vibration,
        ..plenty_shell::alarm::Ring::new(HOUSEHOLD_RING, now())
    };
    if let Err(e) = plenty_shell::ring::start(p, &ring) {
        p.log(&format!("household: the ring couldn't start: {e}"));
        return;
    }
    let Ok(q) = p.without_screen() else {
        return;
    };
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(talk_logic::ring::RING_SECS));
        if plenty_shell::ring::ringing(&q).as_deref() == Some(HOUSEHOLD_RING) {
            let _ = plenty_shell::ring::stop(&q);
        }
    });
}

/// The live channel, on a thread of its own while the app is in front (one at a time).
fn household_listen(p: &'static ShellPhone) {
    use std::sync::atomic::Ordering;
    if flavour(p) != Flavour::Talk || LISTENING.swap(true, Ordering::SeqCst) {
        return;
    }
    crate::frame::after(move || {
        listen_household(p);
        LISTENING.store(false, Ordering::SeqCst);
    });
}

/// The fetch first (it makes this phone one that listens, and takes what already waits), then each poll's messages
/// at once. It stops when the app goes to the back or the server doesn't carry them; the next sync carries on.
fn listen_household(p: &ShellPhone) {
    use std::sync::atomic::Ordering;
    household_round(p);
    let Some(c) = client(p) else {
        return;
    };
    let mut since = 0_i64;
    let mut backoff = plenty_sync::live::Backoff::default();
    while IN_FRONT.load(Ordering::SeqCst) {
        if !c.is_joined() || !c.heard_feature(talk_logic::ring::FEATURE) {
            return;
        }
        let body = talk_logic::ring::live_body(since);
        match c.call("POST", talk_logic::ring::path::LIVE, Some(&body)) {
            Ok(v) => {
                backoff.worked();
                since = v
                    .get("cursor")
                    .and_then(serde_json::Value::as_i64)
                    .filter(|n| *n >= 0)
                    .unwrap_or(since);
                if v.get("messages").is_some() {
                    if let Ok(_one) = HOUSEHOLD.lock() {
                        take_household(p, &c, &v);
                    }
                }
            }
            Err(e) if e.status == 400 || e.status == 404 => return,
            Err(_) => {
                let mut left = backoff.failed();
                while left > 0 && IN_FRONT.load(Ordering::SeqCst) {
                    let step = left.min(1_000);
                    std::thread::sleep(std::time::Duration::from_millis(step));
                    left -= step;
                }
            }
        }
    }
}
