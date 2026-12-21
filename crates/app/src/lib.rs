//! Plenty Talk, Phone, Messages and Contacts in Rust (design handover 1.0.0): the screens wired to the engine
//! (`talk`), the app logic (`talk-logic`) and Plenty Core's pieces. One library for all four apps: it knows which it
//! is from its package name. The phone is reached only through [`AppPhone`] (the shell on Android, nothing on a
//! computer). Every handler borrows the state with `try_borrow_mut`, and nothing calls the store from inside a store
//! callback (the playbook's mistakes list).

// each handler takes the state mutably whether or not it changes it (one borrow, tried, per handler)
#![allow(unused_mut)]

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use plenty_shell::rows::{Query, Row};
use plenty_shell::telecom::{CallsNow, Role};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use talk::callbar::{self, Dial, Show};
use talk::flavour::{Flavour, Tab as TalkTab};
use talk_logic::kept::Kept;
use talk_logic::rows::{Conversation, PhoneContact};
use talk_logic::{fill, w};

// Slint's generated code isn't held to the apps' lints (it indexes and unwraps its own layout caches)
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(TalkWindow);
plenty_ui::colour_glue!(TalkWindow, 1);
// Join Plenty Connect, the one join flow (Plenty Core 0.33.0): `join_open`, `join_back`, `join_close`
plenty_ui::join_glue!(TalkWindow);

#[cfg(target_os = "android")]
mod backups;
mod lists;
mod more;
mod people;
mod shared_rows;

#[cfg(target_os = "android")]
mod android;

/// What the screens ask of the phone (the shell on Android).
pub trait AppPhone {
    /// The package name (which of the four apps).
    fn package(&self) -> String;
    /// Now (ms).
    fn now(&self) -> i64;
    /// The phone's time zone's offset at a moment (ms).
    fn offset(&self, at: i64) -> i64;
    /// A line for the phone's log (ids and counts only).
    fn log(&self, line: &str);
    /// The app's own folder for what it keeps.
    fn files(&self) -> Option<PathBuf>;
    /// The app's whole private folder (where 0.20.4's files are).
    fn app_dir(&self) -> Option<PathBuf>;
    /// The phone's country calling code ("61").
    fn country_code(&self) -> String;
    /// Reads rows from one of Android's stores.
    fn query(&self, q: &Query) -> Option<Vec<Row>>;
    /// The call log's newest calls (JSON).
    fn call_log(&self, max: i32) -> String;
    /// The calls now.
    fn calls_now(&self) -> CallsNow;
    /// Places a call.
    fn place_call(&self, number: &str) -> bool;
    /// Does something to a call.
    fn act(&self, id: &str, what: &str, key: &str) -> bool;
    /// Mutes or unmutes.
    fn mute(&self, on: bool);
    /// Sends the sound somewhere.
    fn route(&self, to: &str);
    /// Whether this app holds a role.
    fn holds(&self, role: Role) -> bool;
    /// Asks for a role.
    fn ask_role(&self, role: Role);
    /// Opens Android's Default apps.
    fn open_default_apps(&self);
    /// Sends a text, keeping it in the outbox first.
    fn send_text(&self, to: &str, body: &str) -> bool;
    /// Opens a web address.
    fn open_link(&self, link: &str);
    /// Asks for permissions the screen needs now.
    fn ask(&self, permissions: &[&str]);
    /// This phone's address on the Wi-Fi and the app's package, for Transfer between devices' Send to a device
    /// nearby; None off the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// Everything as one backup file (its name and bytes), for Send to a device nearby.
    fn everything(&self) -> Option<(String, Vec<u8>)> {
        None
    }
    /// Brings in a whole backup file (what another device sent); `done` gets the words to show, on another thread.
    fn bring_in(&self, _bytes: Vec<u8>, done: Box<dyn FnOnce(String) + Send>) {
        done(String::new());
    }
    /// Deletes calls from the call log (only the default phone app may).
    fn delete_calls(&self, _ids: &[String]) -> bool {
        false
    }
    /// Asks the carrier's voicemail app to fetch a voicemail's recording that isn't on the phone yet.
    fn fetch_voicemail(&self, _uri: &str) -> bool {
        false
    }
    /// A conversation opened: its texts from `address` marked read in Android's store, and its notification gone.
    fn conversation_read(&self, _address: &str) {}
    /// Where the app was asked to open since it was last asked, when Android handed it a new intent while it was
    /// open (see [`go_to`]); `None` when nothing new came.
    fn new_opening(&self) -> Option<Option<String>> {
        None
    }
    /// Deletes rows from one of Android's stores (a text, a conversation); false when it couldn't.
    fn delete_rows(&self, _uri: &str, _filter: &str, _args: &[&str]) -> bool {
        false
    }
    /// Whether this app is joined to a Plenty Connect server.
    fn joined(&self) -> bool {
        false
    }
    /// The carrier's voicemail number ("" when not known).
    fn voicemail(&self) -> String;
    /// Shows the app over the lock screen (only while the call screen is up: the rest of the app never is).
    fn over_lock(&self, on: bool);
    /// Tells the phone the app's own call screen shows (or doesn't any more), so the call's notification doesn't drop
    /// down over the screen's own Answer and Decline.
    fn call_screen_shown(&self, _shown: bool) {}
    /// Several changes to one of Android's stores, all or none.
    fn batch(&self, authority: &str, ops: &[plenty_shell::rows::Op]) -> bool;
    /// Adds a row to one of Android's stores.
    fn insert(&self, uri: &str, values: &serde_json::Map<String, serde_json::Value>) -> bool;
    /// Android's photo picker (never the file picker); `then` gets the picture's bytes, on another thread.
    fn pick_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>);
    /// Android's share sheet with a file.
    fn share_file(&self, name: &str, mime: &str, bytes: &[u8]) -> bool;
    /// A stream's bytes (a voicemail's recording, a picture message's part), at most `max`.
    fn read_bytes(&self, uri: &str, max: i32) -> Option<Vec<u8>>;
    /// Changes a row in one of Android's stores.
    fn update(&self, uri: &str, values: &serde_json::Map<String, serde_json::Value>) -> bool;
    /// Plays a recording with Android's own player; `name` is the file it's kept in while it plays.
    fn play_audio(&self, name: &str, bytes: &[u8], title: &str) -> bool;
    /// Blocks or unblocks a number (Android's blocked numbers; only the default phone or texting app may).
    fn block(&self, number: &str, on: bool) -> bool;
    /// Android's blocked numbers (`None` when this app may not see them).
    fn blocked(&self) -> Option<Vec<String>>;
    /// The SIM's carrier.
    fn carrier(&self) -> String;
    /// Adds a row and gives its address.
    fn insert_uri(
        &self,
        uri: &str,
        values: &serde_json::Map<String, serde_json::Value>,
    ) -> Option<String>;
    /// Writes a stream's bytes (a picture message's part).
    fn write_bytes(&self, uri: &str, bytes: &[u8]) -> bool;
    /// Sends a picture message's bytes; `id` comes back with the answer.
    fn send_mms(&self, pdu: &[u8], id: &str) -> bool;
    /// The conversation for these numbers (made when new).
    fn thread_for(&self, numbers: &[String]) -> Option<i64>;
    /// A shared Settings page this phone builds (Plenty Connect, Sync with another device, Backups, Your data).
    fn shared_page(&self, id: &str) -> Option<plenty_ui::settings::Page>;
    /// A row on those pages; `done` gets the words to show (on another thread). False when it isn't one.
    fn shared_action(&self, id: &str, row: usize, done: Box<dyn FnOnce(String) + Send>) -> bool;
    /// Android's file picker for one file of `mime`; `then` gets its bytes, on another thread.
    fn pick_file(&self, mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>);
    /// A choice on one of those pages (Backups' how often and how many); false when it isn't one.
    fn shared_choice(&self, _key: &str, _value: &plenty_ui::settings::Value) -> bool {
        false
    }
    /// The backup password: `what` is `set` (None forgets it) or `open_backup` (a locked backup being brought in).
    /// `done` gets the words to show, on another thread.
    fn backup_password(
        &self,
        _what: &str,
        _password: Option<String>,
        done: Box<dyn FnOnce(String) + Send>,
    ) {
        done(String::new());
    }
    /// Pairs with another device over Wi-Fi: shows this device's code (`scanned` None) through `show`, or connects
    /// to the code scanned. `check` asks the person whether the six digits match (it waits for the answer); `stop`
    /// ends showing the code; `then` hears the other device's name, or the problem in words ("" when stopped).
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        then(Err(String::new()));
    }
    /// Whether this phone can turn voicemail into words (its processor runs the speech model).
    fn can_transcribe(&self) -> bool {
        false
    }
    /// Whether the speech model is on the phone.
    fn has_words_model(&self) -> bool {
        false
    }
    /// Downloads the speech model from its maker (once); `then` hears the problem in words, if any.
    fn fetch_words_model(&self, then: Box<dyn FnOnce(Result<(), String>) + Send>) {
        then(Err(String::new()));
    }
    /// A voicemail message (its address) turned into words on the phone; `then` gets them, or the problem.
    fn words_of(&self, _uri: &str, then: Box<dyn FnOnce(Result<String, String>) + Send>) {
        then(Err(String::new()));
    }
    /// Who a Plenty Connect join link is for, asked of its server: the household's name and the person the code was
    /// made for; `then` gets them on another thread (both None when the server didn't say).
    fn join_preview(
        &self,
        _link: &plenty_sync::link::JoinLink,
        then: Box<dyn FnOnce(Option<String>, Option<String>) + Send>,
    ) {
        then(None, None);
    }
    /// Joins the household with a join link, with the name typed (None when the code was made for a person), then
    /// sync runs; `then` gets the household's name, or the problem in words, on another thread.
    fn join(
        &self,
        _link: plenty_sync::link::JoinLink,
        _name: Option<String>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        then(Err(String::new()));
    }
    /// Join Plenty Connect's phone side (Plenty Core 0.34.0's `ShellJoin` and join runner: join, hello, the first
    /// round with the loading bar, then Got it): `syncs` what the app syncs, for "Use Plenty Connect?"; `home` the
    /// app's home after Got it; `connect_page` the app's Plenty Connect page, for Join on an app that's joined
    /// (TALK-02). None off a phone.
    fn join_host(
        &self,
        _app: &str,
        _syncs: Vec<String>,
        _home: Box<dyn Fn()>,
        _connect_page: Box<dyn Fn()>,
    ) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        None
    }
    /// Send feedback's details: the app's version, Android's and the phone's model, as the form shows them.
    fn feedback_details(&self) -> String {
        String::new()
    }
    /// What new texts' notifications show on a locked phone (`everything`, `words`, `nothing`).
    fn lock_screen(&self, _choice: &str) {}
    /// Scans a code with the camera; `then` gets what it says.
    fn scan_code(&self, _prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Hide from screenshots: the app's screens show blank in screenshots and the recent apps while on.
    fn secure_screen(&self, _on: bool) {}
    /// Android's fingerprint prompt for App lock; `then` hears whether it opened.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        then(false);
    }
    /// Android's date picker, open on (year, month, day); `then` gets the date picked.
    fn pick_date(&self, _at: (i32, u32, u32), then: crate::DateThen) {
        then(None);
    }
    /// Android's time picker, open on (hour, minute); `then` gets the time picked.
    fn pick_time(&self, _at: (u32, u32), then: crate::TimeThen) {
        then(None);
    }
    /// Sets the scheduled texts' quiet reminders: (reminder id, when), the whole plan.
    fn plan_texts(&self, _plan: &[(String, i64)]) {}
    /// Android's sound picker (ringtones, or notification sounds); `then` gets the sound's address and name.
    fn pick_sound(&self, _ringtone: bool, _current: Option<String>, then: crate::SoundThen) {
        then(None);
    }
    /// A sound's name, as Android gives it.
    fn sound_title(&self, _uri: &str) -> Option<String> {
        None
    }
    /// The SIMs: (phone account id, name).
    fn sims(&self) -> Vec<(String, String)> {
        Vec::new()
    }
    /// Places a call with a SIM ("" for the phone's own choice).
    fn place_call_on(&self, number: &str, _sim: &str) -> bool {
        self.place_call(number)
    }
    /// Whether another app is on the phone.
    fn has_app(&self, _package: &str) -> bool {
        false
    }
    /// Opens another app.
    fn open_app(&self, _package: &str) {}
    /// Opens one of Android's own settings pages (`plenty_shell::files::open_system`'s names).
    fn open_system(&self, _page: &str) {}
    /// Whether the app has an Android permission.
    fn has_permission(&self, _permission: &str) -> bool {
        false
    }
    /// The phone's region ("AU"), "" when it can't be read.
    fn region(&self) -> String {
        String::new()
    }
    /// The first day of the week for the phone's region (Format's examples).
    fn first_day(&self) -> Option<i32> {
        None
    }
    /// Whether the phone is in its dark look (for "Follow the phone").
    fn phone_dark(&self) -> bool {
        true
    }
    /// Puts words on the clipboard (About's version numbers).
    fn copy_text(&self, _label: &str, _text: &str) {}
}

// App lock's screen (Plenty Core's, as Bookmarks): `open_lock` and `wire_lock`
plenty_ui::lock_glue!(TalkWindow);

/// What a date picker hands back: (year, month, day), or nothing.
pub type DateThen = Box<dyn FnOnce(Option<(i32, u32, u32)>) + Send>;
/// What a time picker hands back: (hour, minute), or nothing.
pub type TimeThen = Box<dyn FnOnce(Option<(u32, u32)>) + Send>;
/// What the sound picker hands back: the sound's address and name, or nothing.
pub type SoundThen = Box<dyn FnOnce(Option<(String, String)>) + Send>;

/// A computer: no phone (the app's own tests).
pub struct NoPhone;

impl AppPhone for NoPhone {
    fn package(&self) -> String {
        "org.plentysoftware.talk".into()
    }
    fn now(&self) -> i64 {
        0
    }
    fn offset(&self, _at: i64) -> i64 {
        0
    }
    fn log(&self, _line: &str) {}
    fn files(&self) -> Option<PathBuf> {
        None
    }
    fn app_dir(&self) -> Option<PathBuf> {
        None
    }
    fn country_code(&self) -> String {
        "61".into()
    }
    fn query(&self, _q: &Query) -> Option<Vec<Row>> {
        None
    }
    fn call_log(&self, _max: i32) -> String {
        "[]".into()
    }
    fn calls_now(&self) -> CallsNow {
        CallsNow::default()
    }
    fn place_call(&self, _n: &str) -> bool {
        false
    }
    fn act(&self, _i: &str, _w: &str, _k: &str) -> bool {
        false
    }
    fn mute(&self, _on: bool) {}
    fn route(&self, _to: &str) {}
    fn holds(&self, _r: Role) -> bool {
        false
    }
    fn ask_role(&self, _r: Role) {}
    fn open_default_apps(&self) {}
    fn send_text(&self, _t: &str, _b: &str) -> bool {
        false
    }
    fn open_link(&self, _l: &str) {}
    fn ask(&self, _p: &[&str]) {}
    fn voicemail(&self) -> String {
        String::new()
    }
    fn over_lock(&self, _on: bool) {}
    fn batch(&self, _a: &str, _o: &[plenty_shell::rows::Op]) -> bool {
        false
    }
    fn insert(&self, _u: &str, _v: &serde_json::Map<String, serde_json::Value>) -> bool {
        false
    }
    fn pick_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    fn share_file(&self, _n: &str, _m: &str, _b: &[u8]) -> bool {
        false
    }
    fn read_bytes(&self, _u: &str, _m: i32) -> Option<Vec<u8>> {
        None
    }
    fn update(&self, _u: &str, _v: &serde_json::Map<String, serde_json::Value>) -> bool {
        false
    }
    fn play_audio(&self, _n: &str, _b: &[u8], _t: &str) -> bool {
        false
    }
    fn block(&self, _n: &str, _on: bool) -> bool {
        false
    }
    fn blocked(&self) -> Option<Vec<String>> {
        None
    }
    fn carrier(&self) -> String {
        String::new()
    }
    fn pick_file(&self, _m: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    fn shared_page(&self, _id: &str) -> Option<plenty_ui::settings::Page> {
        None
    }
    fn shared_action(&self, _id: &str, _row: usize, _done: Box<dyn FnOnce(String) + Send>) -> bool {
        false
    }
    fn insert_uri(
        &self,
        _u: &str,
        _v: &serde_json::Map<String, serde_json::Value>,
    ) -> Option<String> {
        None
    }
    fn write_bytes(&self, _u: &str, _b: &[u8]) -> bool {
        false
    }
    fn send_mms(&self, _p: &[u8], _i: &str) -> bool {
        false
    }
    fn thread_for(&self, _n: &[String]) -> Option<i64> {
        None
    }
}

/// The privacy policy's address (handover §5.1).
pub const PRIVACY: &str = "https://apps.plentysoftware.org/privacy/";

/// The screens (the window's `screen`).
pub mod screen {
    /// First open.
    pub const FIRST: i32 = 0;
    /// The default-app step.
    pub const DEFAULT: i32 = 1;
    /// Its help.
    pub const HELP: i32 = 2;
    /// The tabs.
    pub const TABS: i32 = 3;
    /// The dialpad.
    pub const DIALPAD: i32 = 4;
    /// A conversation.
    pub const CONVERSATION: i32 = 5;
    /// A contact.
    pub const CONTACT: i32 = 6;
    /// The call screen.
    pub const CALL: i32 = 7;
    /// Settings.
    pub const SETTINGS: i32 = 8;
    /// Edit contact and New contact.
    pub const EDIT: i32 = 9;
    /// The recycle bin.
    pub const BIN: i32 = 10;
    /// A list (Voicemail, call details, blocked numbers…).
    pub const LIST: i32 = 11;
    /// The join screen: a `plentyconnect://join` link opened with the app.
    pub const JOIN: i32 = 12;
    /// Help (Plenty Core 0.33.0's HelpScreen).
    pub const HELP_PAGE: i32 = 13;
    /// Send feedback (Plenty Core 0.33.0's FeedbackScreen).
    pub const FEEDBACK: i32 = 14;
}

/// Where a `plentyconnect://join` link opens the app (`run`'s `opened`): this, then the link.
pub const JOIN_PLACE: &str = "join_link:";

/// What's on screen and what it was built from.
pub struct Ui {
    f: Flavour,
    k: Kept,
    contacts: Vec<PhoneContact>,
    colours: std::collections::BTreeMap<String, String>,
    shown_contacts: Vec<usize>,
    lines: Vec<talk::calls::Group>,
    convs: Vec<Conversation>,
    thread: Option<Conversation>,
    person: Option<usize>,
    dial: String,
    pending: Option<String>,
    before_call: i32,
    before_sub: i32,
    settings_stack: Vec<String>,
    settings_rows: Vec<Vec<plenty_ui::settings::Row>>,
    tabs: Vec<TalkTab>,
    ringing_shown: Option<String>,
    over_lock: bool,
    more: more::More,
    /// The join link on the join screen.
    join_link: Option<plenty_sync::link::JoinLink>,
    /// The call screen's buttons, in order (`answers::CallButton`'s ids), and the call shown.
    call_keys: Vec<&'static str>,
    call_main: String,
    phone: Rc<dyn AppPhone>,
}

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn col(c: u32) -> slint::Color {
    slint::Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// Days since 1970 and the civil date for a local time (ms).
fn civil(local_ms: i64) -> (i64, i64, u32, u32) {
    let days = local_ms.div_euclid(86_400_000);
    // Howard Hinnant's days-to-civil
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (days, y, m, d)
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// "Today", "Yesterday" or "14 Dec".
fn day_label(at: i64, now: i64, offset: i64) -> String {
    let (d, _, m, day) = civil(at + offset);
    let (today, ..) = civil(now + offset);
    match today - d {
        0 => w("talk_today"),
        1 => w("talk_yesterday"),
        _ => format!(
            "{day} {}",
            MONTHS
                .get((m as usize).saturating_sub(1))
                .copied()
                .unwrap_or("")
        ),
    }
}

/// "6:05 pm".
fn time_label(at: i64, offset: i64) -> String {
    let mins = (at + offset).div_euclid(60_000).rem_euclid(24 * 60);
    let (h, m) = (mins / 60, mins % 60);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{h12}:{m:02} {}", if h < 12 { "am" } else { "pm" })
}

impl Ui {
    fn name_for(&self, number: &str) -> Option<String> {
        self.contacts
            .iter()
            .find(|c| {
                c.contact
                    .phones
                    .iter()
                    .any(|p| talk::numbers::same(&p.value, number))
            })
            .map(|c| c.contact.display(self.k.on("start_name_with_surname")))
    }

    fn colour_of(&self, c: &PhoneContact) -> u32 {
        talk::colour::of(
            self.colours.get(&c.lookup).map(String::as_str),
            &c.contact.display(false),
        )
    }
}

type Shared = Rc<RefCell<Ui>>;

fn load_contacts(phone: &dyn AppPhone, u: &mut Ui) {
    let groups = phone
        .query(&talk_logic::rows::groups_query())
        .map(|r| talk_logic::rows::groups_from_rows(&r))
        .unwrap_or_default();
    u.contacts = phone
        .query(&talk_logic::rows::contacts_query())
        .map(|r| talk_logic::rows::contacts_from_rows(&r, &groups))
        .unwrap_or_default();
    // private contacts (only in Plenty apps), the household's "Family" among them, as 0.20.4
    if u.k.on("show_private_contacts") {
        if let Some(st) = &u.k.store {
            u.contacts.extend(talk_logic::shared::phone_contacts(st));
        }
    }
    let surname = u.k.on("start_name_with_surname");
    u.contacts
        .sort_by_key(|c| c.contact.display(surname).to_lowercase());
    u.colours = u.k.colours();
}

fn load_calls(phone: &dyn AppPhone, u: &mut Ui) {
    let now = phone.now();
    let offset = phone.offset(now);
    let rows = talk_logic::rows::calls_from_log(&phone.call_log(2000), |ms| civil(ms + offset).0);
    u.lines = talk::calls::group(&rows, u.k.on("group_subsequent_calls"));
}

fn load_conversations(phone: &dyn AppPhone, u: &mut Ui) {
    let canonical = phone
        .query(&talk_logic::rows::canonical_query())
        .unwrap_or_default();
    u.convs = phone
        .query(&talk_logic::rows::conversations_query())
        .map(|r| talk_logic::rows::conversations_from_rows(&r, &canonical))
        .unwrap_or_default();
}

fn person_line(u: &Ui, number: &str, title: &str) -> (String, slint::Color, slint::Color) {
    let c = u.contacts.iter().find(|c| {
        c.contact
            .phones
            .iter()
            .any(|p| talk::numbers::same(&p.value, number))
    });
    let colour = c
        .map(|c| u.colour_of(c))
        .unwrap_or_else(|| talk::colour::automatic(title));
    (
        plenty_ui::people::initial(title),
        col(colour),
        col(plenty_ui::people::ink(colour)),
    )
}

fn show_tab(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui) {
    let Some(tab) = u
        .tabs
        .get(win.get_tab() as usize)
        .copied()
        .or(if u.f == Flavour::Contacts {
            Some(TalkTab::Contacts)
        } else {
            None
        })
    else {
        return;
    };
    let now = phone.now();
    let offset = phone.offset(now);
    let app = u.f.short_name();
    win.set_off_card(SharedString::new());
    win.set_chips(model(Vec::new()));
    win.set_main_label(SharedString::new());
    win.set_archive_label(SharedString::new());
    let pinned: Vec<PinnedPerson> = u
        .contacts
        .iter()
        .filter(|c| c.contact.starred)
        .take(8)
        .map(|c| {
            let name = c.contact.display(false);
            let colour = u.colour_of(c);
            PinnedPerson {
                name: c.contact.given.clone().into(),
                spoken: name.clone().into(),
                initial: plenty_ui::people::initial(&name).into(),
                photo: slint::Image::default(),
                has_photo: false,
                colour: col(colour),
                ink: col(plenty_ui::people::ink(colour)),
            }
        })
        .collect();
    // the Pin row's + picks someone to pin (up to 8 shown)
    win.set_can_pin(
        u.contacts
            .iter()
            .any(|c| !c.contact.starred && !c.raw.is_empty()),
    );
    win.set_pinned(model(pinned));
    match tab {
        TalkTab::Calls => {
            win.set_tab_kind(0);
            win.set_tab_title(w("talk_calls").into());
            win.set_search_hint(w("talk_search_calls").into());
            win.set_main_label(w("talk_dialpad").into());
            if !phone.holds(Role::Dialer) {
                win.set_off_card(fill("talk_phone_off", &[app]).into());
                win.set_off_button(fill("talk_use_for_calls", &[app]).into());
            }
            let mut last_head = String::new();
            let cc = phone.country_code();
            // All, Missed, Incoming, Outgoing (0.20.4's call history filter), only once there are calls
            if !u.lines.is_empty() {
                win.set_chips(model(
                    CALL_CHIPS
                        .iter()
                        .map(|k| SharedString::from(w(k)))
                        .collect(),
                ));
            }
            let calls: Vec<CallLine> = call_indexes(u, win)
                .into_iter()
                .filter_map(|i| u.lines.get(i))
                .filter_map(|g| {
                    let c = g.first()?;
                    let known = u.name_for(&c.number);
                    let warning = talk_logic::answers::verdict_words(
                        &talk_logic::answers::scam_verdict(&u.k, &cc, &c.number, known.is_some()),
                    );
                    // a hidden number has no name and no number: say so (it showed as " (2)")
                    let title = known.unwrap_or_else(|| {
                        if talk::numbers::hidden(&c.number) || c.number.trim().is_empty() {
                            w("talk_hidden_number")
                        } else if c.name.trim().is_empty() {
                            talk::numbers::format_au(&c.number)
                        } else {
                            c.name.clone()
                        }
                    });
                    let (initial, colour, ink) = person_line(u, &c.number, &title);
                    let head = day_label(c.start, now, offset);
                    let show_head = if head != last_head {
                        last_head = head.clone();
                        head
                    } else {
                        String::new()
                    };
                    let count = if g.count() > 1 {
                        format!(" ({})", g.count())
                    } else {
                        String::new()
                    };
                    let note = talk::notes::note(&u.k.notes, &c.id, c.start).unwrap_or_default();
                    Some(CallLine {
                        title: format!("{title}{count}").into(),
                        line: format!(
                            "{} · {}",
                            talk::numbers::format_au(&c.number),
                            time_label(c.start, offset)
                        )
                        .into(),
                        note: note.into(),
                        warning: warning.clone().into(),
                        initial: initial.into(),
                        colour,
                        ink,
                        // what a screen reader says: who, missed, when, and the scam mark
                        spoken: {
                            let mut words = format!("{title}{count}");
                            if c.kind == talk::records::call_type::MISSED {
                                words.push_str(&format!(", {}", w("talk_missed_call")));
                            }
                            words.push_str(&format!(", {}", time_label(c.start, offset)));
                            if !warning.is_empty() {
                                words.push_str(&format!(", {warning}"));
                            }
                            words.into()
                        },
                        missed: c.kind == talk::records::call_type::MISSED,
                        head: show_head.into(),
                    })
                })
                .collect();
            let needs: Vec<NeedRow> = if u.k.on("talk_show_needs_you") {
                talk::calls::needs_you(&u.lines, &[], now)
                    .into_iter()
                    .take(talk::calls::MAX)
                    .filter_map(|n| match n {
                        talk::calls::Need::Call(g, count) => {
                            let c = g.first()?;
                            let who = u.name_for(&c.number).unwrap_or_else(|| c.name.clone());
                            let what = if count > 1 {
                                fill("talk_missed_calls", &[&count.to_string()])
                            } else {
                                w("talk_missed_call")
                            };
                            Some(NeedRow {
                                icon: slint::Image::load_from_svg_data(
                                    plenty_ui::icons::svg("call").unwrap_or_default(),
                                )
                                .unwrap_or_default(),
                                text: format!("{who} · {what}").into(),
                                button: w("talk_call_back").into(),
                            })
                        }
                        talk::calls::Need::Text(_) => None,
                    })
                    .collect()
            } else {
                Vec::new()
            };
            win.set_needs(model(needs));
            if u.lines.is_empty() {
                win.set_empty_line(w("talk_calls_empty").into());
                win.set_empty_button(w("talk_open_dialpad").into());
            } else if calls.is_empty() {
                win.set_empty_line(w("talk_no_calls_match").into());
                win.set_empty_button(SharedString::new());
            } else {
                win.set_empty_line(SharedString::new());
            }
            win.set_calls(model(calls));
        }
        TalkTab::Messages => {
            win.set_tab_kind(1);
            win.set_tab_title(w("talk_messages").into());
            win.set_search_hint(w("talk_search_messages").into());
            win.set_main_label(w("talk_start_conversation").into());
            if !phone.holds(Role::Sms) {
                win.set_off_card(fill("talk_texting_off", &[app]).into());
                win.set_off_button(fill("talk_use_for_texts", &[app]).into());
            }
            let archived: Vec<i64> =
                u.k.get(talk_logic::takeover::TEXTS_FILE, "archived")
                    .and_then(|v| serde_json::from_value(v).ok())
                    .unwrap_or_default();
            if !archived.is_empty() {
                win.set_archive_label(
                    fill("talk_archive_count", &[&archived.len().to_string()]).into(),
                );
            }
            let cc = phone.country_code();
            let convs: Vec<ConvLine> = conv_indexes(u, win)
                .into_iter()
                .filter_map(|i| u.convs.get(i))
                .map(|c| {
                    let names: Vec<String> = c
                        .numbers
                        .iter()
                        .map(|n| u.name_for(n).unwrap_or_else(|| talk::numbers::format_au(n)))
                        .collect();
                    let title = names.join(", ");
                    let (initial, colour, ink) = person_line(
                        u,
                        c.numbers.first().map(String::as_str).unwrap_or(""),
                        &title,
                    );
                    let code = if u.k.on_in(talk::settings::MESSAGE_EXTRAS, "copy_codes") {
                        talk::texts::code_in(&c.snippet)
                            .map(|code| fill("talk_copy_code", &[&code]))
                            .unwrap_or_default()
                    } else {
                        String::new()
                    };
                    ConvLine {
                        spoken: format!("{title}: {}", c.snippet).into(),
                        title: title.into(),
                        snippet: c.snippet.clone().into(),
                        time: if day_label(c.date, now, offset) == w("talk_today") {
                            time_label(c.date, offset)
                        } else {
                            day_label(c.date, now, offset)
                        }
                        .into(),
                        unread: !c.read,
                        initial: initial.into(),
                        colour,
                        ink,
                        code: code.into(),
                        warning: if c.numbers.len() == 1 {
                            c.numbers
                                .first()
                                .map(|n| {
                                    talk_logic::answers::verdict_words(
                                        &talk_logic::answers::scam_verdict(
                                            &u.k,
                                            &cc,
                                            n,
                                            u.name_for(n).is_some(),
                                        ),
                                    )
                                })
                                .unwrap_or_default()
                                .into()
                        } else {
                            SharedString::new()
                        },
                    }
                })
                .collect();
            if u.convs.iter().all(|c| archived.contains(&c.thread)) {
                win.set_empty_line(w("talk_messages_empty").into());
                win.set_empty_button(w("talk_start_conversation").into());
            } else if convs.is_empty() {
                win.set_empty_line(w("talk_no_texts_match").into());
                win.set_empty_button(SharedString::new());
            } else {
                win.set_empty_line(SharedString::new());
            }
            win.set_conversations(model(convs));
        }
        TalkTab::Contacts => {
            win.set_tab_kind(2);
            win.set_tab_title(w("talk_contacts").into());
            win.set_search_hint(w("talk_search_contacts").into());
            win.set_main_label(w("talk_add_contact").into());
            // without Android's contacts permission the list can only be empty: say so, with the one button that asks
            if !phone.has_permission(READ_CONTACTS) {
                win.set_off_card(fill("talk_contacts_off", &[app]).into());
                win.set_off_button(w("talk_allow_contacts").into());
            }
            let chips: Vec<SharedString> = contact_chips(u)
                .into_iter()
                .map(|(name, _)| name.into())
                .collect();
            let search = win.get_search().to_lowercase();
            let surname = u.k.on("start_name_with_surname");
            let mut last = String::new();
            let lines: Vec<ContactLine> = contact_indexes(u, win)
                .into_iter()
                .filter_map(|i| u.contacts.get(i))
                .map(|c| {
                    let name = c.contact.display(surname);
                    let letter = plenty_ui::people::letter(&name);
                    let head = if letter != last {
                        last = letter.clone();
                        letter
                    } else {
                        String::new()
                    };
                    let colour = u.colour_of(c);
                    ContactLine {
                        title: name.clone().into(),
                        line: c.contact.groups.first().cloned().unwrap_or_default().into(),
                        initial: plenty_ui::people::initial(&name).into(),
                        colour: col(colour),
                        ink: col(plenty_ui::people::ink(colour)),
                        head: head.into(),
                        emergency: talk_logic::people::is_emergency(&c.contact),
                    }
                })
                .collect();
            let nobody = u.contacts.is_empty();
            // no chips while there's nobody (one line and one button: Standard §5.1)
            win.set_chips(model(if nobody { Vec::new() } else { chips }));
            if lines.is_empty() && search.is_empty() && win.get_chip() <= 0 {
                win.set_empty_line(w("talk_contacts_empty").into());
                win.set_empty_button(w("talk_add_contact").into());
            } else if lines.is_empty() {
                win.set_empty_line(w("talk_no_contacts_match").into());
                win.set_empty_button(SharedString::new());
            } else {
                win.set_empty_line(SharedString::new());
            }
            win.set_contacts(model(lines));
        }
    }
}

/// The Calls tab's chips (0.20.4's call history filter).
const CALL_CHIPS: [&str; 4] = [
    "talk_all",
    "talk_missed_calls_chip",
    "talk_incoming_chip",
    "talk_outgoing_chip",
];

/// The call lines the Calls tab shows now (its chip and the search), as places in `u.lines`.
fn call_indexes(u: &Ui, win: &TalkWindow) -> Vec<usize> {
    use talk::records::call_type;
    let search = win.get_search().to_lowercase();
    let chip = if win.get_tab_kind() == 0 {
        win.get_chip().max(0)
    } else {
        0
    };
    u.lines
        .iter()
        .enumerate()
        .filter(|(_, g)| {
            let Some(c) = g.first() else {
                return false;
            };
            let kind_ok = match chip {
                1 => c.kind == call_type::MISSED || c.kind == call_type::REJECTED,
                2 => c.kind == call_type::INCOMING,
                3 => c.kind == call_type::OUTGOING,
                _ => true,
            };
            kind_ok
                && (search.is_empty()
                    || u.name_for(&c.number)
                        .unwrap_or_else(|| c.name.clone())
                        .to_lowercase()
                        .contains(&search)
                    || talk::numbers::dial_match(&search, "", &c.number).is_some())
        })
        .map(|(i, _)| i)
        .collect()
}

/// The conversations the Messages tab shows now (not archived, and the search), as places in `u.convs`.
fn conv_indexes(u: &Ui, win: &TalkWindow) -> Vec<usize> {
    let archived: Vec<i64> =
        u.k.get(talk_logic::takeover::TEXTS_FILE, "archived")
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
    let search = win.get_search().to_lowercase();
    let pinned = talk_logic::pages::pinned_conversations(&u.k);
    let mut out: Vec<usize> = u
        .convs
        .iter()
        .enumerate()
        .filter(|(_, c)| !archived.contains(&c.thread))
        .filter(|(_, c)| {
            search.is_empty()
                || c.snippet.to_lowercase().contains(&search)
                || c.numbers.iter().any(|n| {
                    u.name_for(n)
                        .is_some_and(|name| name.to_lowercase().contains(&search))
                        || talk::numbers::dial_match(&search, "", n).is_some()
                })
        })
        .map(|(i, _)| i)
        .collect();
    // pinned conversations first (0.20.4), each list still newest first
    out.sort_by_key(|i| !u.convs.get(*i).is_some_and(|c| pinned.contains(&c.thread)));
    out
}

/// Contacts' chips: All, Favourites (when someone's starred), then each group. `None` for All, `Some("")` for
/// Favourites, else the group's name.
fn contact_chips(u: &Ui) -> Vec<(String, Option<String>)> {
    let mut groups: Vec<String> = Vec::new();
    for c in &u.contacts {
        for g in &c.contact.groups {
            if !groups.contains(g) {
                groups.push(g.clone());
            }
        }
    }
    groups.sort();
    let mut chips = vec![(w("talk_all"), None)];
    if u.contacts.iter().any(|c| c.contact.starred) {
        chips.push((w("talk_favourites"), Some(String::new())));
    }
    chips.extend(groups.into_iter().map(|g| (g.clone(), Some(g))));
    chips
}

/// The contacts the Contacts tab shows now, in order (its chip, accounts shown, search, only with numbers).
fn contact_indexes(u: &Ui, win: &TalkWindow) -> Vec<usize> {
    let search = win.get_search().to_lowercase();
    let surname = u.k.on("start_name_with_surname");
    let chips = contact_chips(u);
    let chip = chips
        .get(win.get_chip().max(0) as usize)
        .and_then(|c| c.1.clone());
    let only_numbers = u.k.on("show_only_contacts_with_numbers");
    let hidden = talk_logic::pages::hidden_accounts(&u.k);
    u.contacts
        .iter()
        .enumerate()
        .filter(|(_, c)| match chip.as_deref() {
            None => true,
            Some("") => c.contact.starred,
            Some(g) => c.contact.groups.iter().any(|x| x == g),
        })
        .filter(|(_, c)| talk_logic::pages::account_shown(&hidden, c))
        .filter(|(_, c)| !only_numbers || !c.contact.phones.is_empty())
        .filter(|(_, c)| {
            search.is_empty()
                || c.contact.display(surname).to_lowercase().contains(&search)
                || c.contact
                    .phones
                    .iter()
                    .any(|p| talk::numbers::dial_match(&search, "", &p.value).is_some())
        })
        .map(|(i, _)| i)
        .collect()
}

fn show_dialpad(win: &TalkWindow, u: &Ui) {
    win.set_dial_number(u.dial.clone().into());
    win.set_dial_hidden(u.k.on("hide_dialpad_numbers"));
    let mut matches = Vec::new();
    if !u.dial.is_empty() {
        for c in &u.contacts {
            let name = c.contact.display(false);
            if let Some(p) = c
                .contact
                .phones
                .iter()
                .find(|p| talk::numbers::dial_match(&u.dial, &name, &p.value).is_some())
            {
                let colour = u.colour_of(c);
                matches.push(MatchLine {
                    title: name.clone().into(),
                    number: p.value.clone().into(),
                    initial: plenty_ui::people::initial(&name).into(),
                    colour: col(colour),
                    ink: col(plenty_ui::people::ink(colour)),
                });
            }
        }
    }
    let more = matches.len().saturating_sub(3);
    matches.truncate(3);
    win.set_dial_more(if more > 0 {
        format!("+{more}").into()
    } else {
        SharedString::new()
    });
    win.set_dial_matches(model(matches));
}

/// A text or picture message on screen: when, mine, words, picture, id (picture messages' ids negative).
type ShownText = (i64, bool, String, Option<slint::Image>, i64);

fn open_conversation(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, c: Conversation) {
    let now = phone.now();
    let offset = phone.offset(now);
    let texts = phone
        .query(&talk_logic::rows::thread_texts_query(c.thread))
        .map(|r| talk_logic::rows::texts_from_rows(&r))
        .unwrap_or_default();
    let list: Vec<(i64, String)> = texts.iter().map(|t| (t.id, t.body.clone())).collect();
    let found = talk::texts::collect(&list);
    // picture messages, merged in by time (the newest 40 with their pictures)
    let mms = if c.thread > 0 {
        phone
            .query(&talk_logic::rows::mms_thread_query(c.thread))
            .map(|r| talk_logic::rows::mms_from_rows(&r))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let skip = mms.len().saturating_sub(40);
    let mut shown: Vec<ShownText> = texts
        .iter()
        .filter(|t| !found.hidden.contains(&t.id))
        .map(|t| (t.date, t.kind != 1, t.body.clone(), None, t.id))
        .collect();
    for m in mms.iter().skip(skip) {
        let parts = phone
            .query(&talk_logic::rows::mms_parts_query(m.id))
            .map(|r| talk_logic::rows::mms_parts_from_rows(&r))
            .unwrap_or_default();
        let words: Vec<String> = parts
            .iter()
            .filter(|p| p.content_type.starts_with("text/plain"))
            .map(|p| p.text.clone())
            .collect();
        let picture = parts
            .iter()
            .find(|p| p.content_type.starts_with("image/"))
            .and_then(|p| {
                phone.read_bytes(&format!("content://mms/part/{}", p.id), 8 * 1024 * 1024)
            })
            .and_then(|b| more::image_of(&b, 720));
        shown.push((m.date, m.mine, words.join("\n"), picture, -m.id));
    }
    shown.sort_by_key(|x| x.0);
    let mut last = String::new();
    let bubbles: Vec<Bubble> = shown
        .into_iter()
        .map(|(date, mine, body, picture, id)| {
            let t = talk::records::Text {
                id,
                date,
                body,
                kind: if mine { 2 } else { 1 },
                ..talk::records::Text::default()
            };
            let day = day_label(t.date, now, offset);
            let head = if day != last {
                last = day.clone();
                day
            } else {
                String::new()
            };
            Bubble {
                has_picture: picture.is_some(),
                picture: picture.unwrap_or_default(),
                text: t.body.clone().into(),
                mine: t.kind != 1,
                time: time_label(t.date, offset).into(),
                head: head.into(),
                reactions: found
                    .on_message
                    .get(&t.id)
                    .map(|r| r.join(" "))
                    .unwrap_or_default()
                    .into(),
                key: i32::try_from(t.id).unwrap_or(0),
            }
        })
        .collect();
    let title: Vec<String> = c
        .numbers
        .iter()
        .map(|n| u.name_for(n).unwrap_or_else(|| talk::numbers::format_au(n)))
        .collect();
    let first = c.numbers.first().cloned().unwrap_or_default();
    let (_, colour, _) = person_line(u, &first, &title.join(", "));
    win.set_person_colour(colour);
    win.set_conv_title(title.join(", ").into());
    win.set_conv_line(talk::numbers::format_au(&first).into());
    win.set_bubbles(model(bubbles));
    // 0.20.4's five until the person changes the list
    let replies = lists::replies(u);
    // opening a conversation reads it: its texts marked read in Android's store, and its notification gone
    let unread = texts
        .iter()
        .find(|t| t.kind == 1 && !t.read)
        .map(|t| t.address.clone())
        .or_else(|| {
            mms.iter()
                .any(|m| !m.mine && !m.read)
                .then(|| c.numbers.first().cloned())
                .flatten()
        });
    if let Some(a) = unread {
        phone.conversation_read(&a);
    }
    win.set_quick_replies(model(replies.into_iter().map(SharedString::from).collect()));
    win.set_draft_hint(w("talk_text_message").into());
    win.set_can_call(u.f.calls());
    win.set_can_text(u.f.texting());
    // a text being forwarded goes in the box of the conversation chosen for it
    if let Some(text) = u.more.forward.take() {
        win.set_draft(text.into());
    }
    u.thread = Some(c);
    mark_beside(win);
    u.before_sub = win.get_screen();
    win.set_screen(screen::CONVERSATION);
    // a picture shared to the app: sent here as a picture message (with any words in the box) once the person says
    if let Some(bytes) = u.more.forward_picture.take() {
        shared_rows::ask(
            win,
            &w("talk_send_picture_title"),
            &w("talk_send_picture_body"),
            &w("talk_send"),
            &w("cancel"),
            move |win, phone, u| more::send_picture(win, phone, u, &bytes),
        );
    }
}

/// A row of a centred menu.
fn menu_item(title: String, line: String) -> MenuItem {
    MenuItem {
        title: title.into(),
        line: line.into(),
        ticked: false,
        danger: false,
    }
}

fn open_person(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, i: usize) {
    let Some(c) = u.contacts.get(i) else {
        return;
    };
    let name = c.contact.display(u.k.on("start_name_with_surname"));
    let colour = u.colour_of(c);
    win.set_person_title(name.clone().into());
    win.set_person_initial(plenty_ui::people::initial(&name).into());
    win.set_person_colour(col(colour));
    win.set_person_ink(col(plenty_ui::people::ink(colour)));
    let photo = more::photo_of(phone, &c.contact.id).and_then(|b| more::image_of(&b, 288));
    win.set_person_has_photo(photo.is_some());
    win.set_person_photo(photo.unwrap_or_default());
    // the quick actions under the name, and More's menu (TALK-12)
    let has_number = !c.contact.phones.is_empty();
    win.set_person_can_call(has_number && u.f.calls());
    win.set_person_can_text(has_number && u.f.texting());
    win.set_person_can_email(!c.contact.emails.is_empty());
    let emergency = talk_logic::people::is_emergency(&c.contact);
    let mut more: Vec<(MenuItem, &str)> =
        vec![(menu_item(w("talk_edit_contact"), String::new()), "edit")];
    if u.f.calls() || u.f.texting() {
        more.push((
            menu_item(w("talk_see_everything"), String::new()),
            "timeline",
        ));
    }
    more.push((
        menu_item(
            w("talk_emergency"),
            w(if emergency {
                "talk_yes_emergency"
            } else {
                "talk_no_emergency"
            }),
        ),
        "emergency",
    ));
    more.push((menu_item(w("talk_share_qr"), String::new()), "qr"));
    win.set_person_more(model(more.iter().map(|(m, _)| m.clone()).collect()));
    win.set_person_more_ids(model(
        more.iter().map(|(_, id)| SharedString::from(*id)).collect(),
    ));
    let mut d: Vec<DetailLine> = Vec::new();
    let group = |label: &str| DetailLine {
        label: w(label).into(),
        value: SharedString::new(),
        kind: SharedString::new(),
        action: SharedString::new(),
        group: true,
    };
    if !c.contact.phones.is_empty() {
        d.push(group("talk_phone_numbers"));
        for p in &c.contact.phones {
            d.push(DetailLine {
                label: SharedString::new(),
                value: talk::numbers::format_au(&p.value).into(),
                kind: talk_logic::edit::phone_word(p.kind, &p.label).into(),
                action: format!("call:{}", p.value).into(),
                group: false,
            });
        }
    }
    if !c.contact.emails.is_empty() {
        d.push(group("talk_emails"));
        for e in &c.contact.emails {
            d.push(DetailLine {
                label: SharedString::new(),
                value: e.value.clone().into(),
                kind: talk_logic::edit::place_word(e.kind, &e.label).into(),
                action: format!("email:{}", e.value).into(),
                group: false,
            });
        }
    }
    if !c.contact.addresses.is_empty() {
        d.push(group("talk_addresses"));
        for a in &c.contact.addresses {
            let parts: Vec<&str> = [
                a.street.as_str(),
                a.city.as_str(),
                a.region.as_str(),
                a.postcode.as_str(),
                a.country.as_str(),
            ]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect();
            d.push(DetailLine {
                label: SharedString::new(),
                value: if parts.is_empty() {
                    a.value.clone()
                } else {
                    parts.join(", ")
                }
                .into(),
                kind: talk_logic::edit::place_word(a.kind, &a.label).into(),
                action: SharedString::new(),
                group: false,
            });
        }
    }
    if !c.contact.dates.is_empty() {
        d.push(group("talk_dates"));
        for x in &c.contact.dates {
            d.push(DetailLine {
                label: SharedString::new(),
                value: x.value.clone().into(),
                kind: SharedString::new(),
                action: SharedString::new(),
                group: false,
            });
        }
    }
    if !c.contact.company.is_empty() || !c.contact.job.is_empty() {
        d.push(group("talk_work"));
        d.push(DetailLine {
            label: SharedString::new(),
            value: [c.contact.company.as_str(), c.contact.job.as_str()]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(", ")
                .into(),
            kind: SharedString::new(),
            action: SharedString::new(),
            group: false,
        });
    }
    if !c.contact.notes.is_empty() {
        d.push(group("talk_notes"));
        d.push(DetailLine {
            label: SharedString::new(),
            value: c.contact.notes.clone().into(),
            kind: SharedString::new(),
            action: SharedString::new(),
            group: false,
        });
    }
    d.extend(people::contact_lines(phone, u, i));
    win.set_details(model(d));
    u.person = Some(i);
    mark_beside(win);
    u.before_sub = win.get_screen();
    win.set_screen(screen::CONTACT);
}

/// Calls a number from the app's own shortcuts: never a second call without asking (Declan, 16 December 2026).
fn call(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, number: &str) {
    if number.trim().is_empty() {
        return;
    }
    let now = phone.calls_now();
    let calls = talk_logic::answers::bar_calls(&now, &|n: &str| u.name_for(n));
    match callbar::dial(&calls, number) {
        Dial::Now => {
            // the number's own SIM, if one was chosen (0.20.4's remember_sim_*)
            let sim = talk_logic::people::sim_for(&u.k, number).unwrap_or_default();
            if !phone.place_call_on(&talk::numbers::dialable(number), &sim) {
                phone.ask(&["android.permission.CALL_PHONE"]);
            }
        }
        Dial::OpenCall(_) => {
            u.before_call = win.get_screen();
            win.set_screen(screen::CALL);
        }
        Dial::Ask => {
            let who = u
                .name_for(number)
                .unwrap_or_else(|| talk::numbers::format_au(number));
            u.pending = Some(number.to_string());
            win.set_ask_title(w("talk_on_a_call_title").into());
            win.set_ask_body(fill("talk_on_a_call_body", &[&who]).into());
            win.set_ask_open(true);
        }
    }
}

fn refresh_calls(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    refresh_call_state(win, phone, u);
    let on_call_screen = win.get_screen() == screen::CALL;
    if u.over_lock != on_call_screen {
        u.over_lock = on_call_screen;
        phone.over_lock(on_call_screen);
        phone.call_screen_shown(on_call_screen);
    }
}

fn refresh_call_state(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let now = phone.calls_now();
    let calls = talk_logic::answers::bar_calls(&now, &|n: &str| u.name_for(n));
    match callbar::show(&calls, phone.now()) {
        Show::Nothing => {
            win.set_call_pad(false);
            win.set_bar_shown(false);
            u.ringing_shown = None;
            if win.get_screen() == screen::CALL {
                win.set_screen(u.before_call.max(screen::TABS));
            }
        }
        Show::Ringing(id) => {
            let c = now.calls.iter().find(|c| c.id == id);
            let number = c.map(|c| c.number.clone()).unwrap_or_default();
            let title = if talk::numbers::hidden(&number) {
                w("talk_hidden_number")
            } else {
                u.name_for(&number)
                    .unwrap_or_else(|| talk::numbers::format_au(&number))
            };
            let (initial, colour, ink) = person_line(u, &number, &title);
            win.set_call_ringing(true);
            win.set_call_pad(false);
            win.set_call_top(w("talk_incoming_call").into());
            // the number under the name only when the name isn't the number itself (an unknown caller showed it twice)
            let known = u.name_for(&number).is_some();
            win.set_call_name(title.into());
            win.set_call_number(if known {
                talk::numbers::format_au(&number).into()
            } else {
                SharedString::new()
            });
            win.set_call_initial(initial.into());
            win.set_call_colour(colour);
            win.set_call_ink(ink);
            if u.ringing_shown.as_deref() != Some(id.as_str()) {
                u.ringing_shown = Some(id);
                if win.get_screen() != screen::CALL {
                    u.before_call = win.get_screen();
                }
                win.set_screen(screen::CALL);
            }
        }
        Show::Bar(b) => {
            u.ringing_shown = None;
            win.set_call_ringing(false);
            win.set_bar_shown(true);
            win.set_bar_title(b.title.clone().into());
            let time = b.time.clone().unwrap_or_else(|| w("talk_calling"));
            win.set_bar_time(time.clone().into());
            win.set_bar_muted(now.muted);
            win.set_bar_speaker(now.route == "speaker");
            win.set_bar_spoken(talk_logic::answers::bar_spoken(&b.title, &time).into());
            win.set_call_top(time.into());
            // the person's name, or an unknown number written as numbers are everywhere else ("0400 000 111"), with
            // the number under a name only
            let number = now
                .calls
                .iter()
                .find(|c| c.id == b.call)
                .map(|c| c.number.clone())
                .unwrap_or_default();
            let known = !number.is_empty() && u.name_for(&number).is_some();
            let shown = if known || talk::numbers::hidden(&number) || number.is_empty() {
                b.title.clone()
            } else {
                talk::numbers::format_au(&number)
            };
            win.set_call_name(shown.clone().into());
            win.set_bar_title(shown.into());
            win.set_call_number(if known {
                talk::numbers::format_au(&number).into()
            } else {
                SharedString::new()
            });
            let icon = |n: &str| {
                slint::Image::load_from_svg_data(plenty_ui::icons::svg(n).unwrap_or_default())
                    .unwrap_or_default()
            };
            let buttons = talk_logic::answers::call_buttons(&now, &b.call);
            u.call_keys = buttons.iter().map(|x| x.id).collect();
            u.call_main = b.call.clone();
            let keys: Vec<CallKey> = buttons
                .iter()
                .map(|x| CallKey {
                    icon: icon(x.icon),
                    label: w(x.word).into(),
                    on: x.on,
                    enabled: x.enabled,
                })
                .collect();
            win.set_call_keys(model(keys));
        }
    }
}

fn show_settings(win: &TalkWindow, u: &mut Ui) {
    let page = match u.settings_stack.last() {
        Some(id) => talk_logic::pages::page(u.f, &u.k, id)
            .or_else(|| u.phone.shared_page(id))
            .or_else(|| talk_logic::pages::shared_page(&u.k, id, &settings_ctx(u)))
            .or_else(|| {
                (id == plenty_ui::settings::ids::PERMISSIONS)
                    .then(|| permissions_page(u.f, u.phone.as_ref()))
            })
            .or_else(|| {
                (id == talk_logic::pages::ids::ACCOUNTS).then(|| {
                    talk_logic::pages::accounts(&u.k, &talk_logic::pages::accounts_of(&u.contacts))
                })
            }),
        None => Some(talk_logic::pages::main(u.f)),
    };
    let Some(p) = page else {
        u.settings_stack.pop();
        return;
    };
    win.set_settings_title(
        if u.settings_stack.is_empty() {
            w("settings")
        } else {
            p.title.clone()
        }
        .into(),
    );
    win.set_settings_header(
        if u.settings_stack.is_empty() {
            u.f.short_name().to_string()
        } else {
            p.title.clone()
        }
        .into(),
    );
    win.set_settings_line(p.description.clone().into());
    win.set_settings_main(u.settings_stack.is_empty());
    win.set_settings_search(SharedString::new());
    u.settings_rows = p.sections.iter().map(|s| s.rows.clone()).collect();
    win.set_settings_sections(settings_sections(&p));
    win.set_screen(screen::SETTINGS);
}

/// Settings' search: every page's rows that match, under their page's name (they still work when tapped); the
/// page as it was when the search is emptied.
fn settings_search(win: &TalkWindow, u: &mut Ui, query: &str) {
    if query.trim().is_empty() {
        show_settings(win, u);
        return;
    }
    use plenty_ui::settings::ids as sids;
    use talk_logic::pages::ids;
    let mut pages = vec![talk_logic::pages::main(u.f)];
    for id in [
        ids::TABS,
        ids::CALLS,
        ids::VOICEMAIL,
        ids::MESSAGES,
        ids::CONTACTS,
        ids::BLOCKING,
        sids::PRIVACY,
        sids::NOTIFICATIONS,
    ] {
        pages.extend(talk_logic::pages::page(u.f, &u.k, id));
    }
    let cx = settings_ctx(u);
    for id in [
        sids::MAKE_IT_YOURS,
        sids::ACCESSIBILITY,
        sids::LANGUAGE,
        sids::FORMAT,
        sids::ABOUT,
    ] {
        pages.extend(talk_logic::pages::shared_page(&u.k, id, &cx));
    }
    for id in [
        sids::CONNECT,
        sids::OTHER_SYNC,
        sids::BACKUPS,
        sids::YOUR_DATA,
    ] {
        pages.extend(u.phone.shared_page(id));
    }
    pages.push(talk_logic::pages::accounts(
        &u.k,
        &talk_logic::pages::accounts_of(&u.contacts),
    ));
    pages.push(permissions_page(u.f, u.phone.as_ref()));
    let p = plenty_ui::settings::results(&pages, query);
    u.settings_rows = p.sections.iter().map(|s| s.rows.clone()).collect();
    win.set_settings_sections(settings_sections(&p));
}

/// What Plenty Core's shared Settings pages need.
fn settings_ctx(u: &Ui) -> plenty_ui::shared::Ctx {
    let now = u.phone.now();
    let (_, y, m, d) = civil(now + u.phone.offset(now));
    talk_logic::pages::ctx(
        u.f,
        &u.k,
        &u.phone.region(),
        u.phone.first_day(),
        (i32::try_from(y).unwrap_or(2026), m, d),
    )
}

/// Android's permission to read the contacts (what the Contacts list needs).
const READ_CONTACTS: &str = "android.permission.READ_CONTACTS";
const PERM_CONTACTS: &[&str] = &[
    "android.permission.READ_CONTACTS",
    "android.permission.WRITE_CONTACTS",
];
const PERM_PHONE: &[&str] = &[
    "android.permission.READ_PHONE_STATE",
    "android.permission.CALL_PHONE",
];
const PERM_CALL_LOG: &[&str] = &[
    "android.permission.READ_CALL_LOG",
    "android.permission.WRITE_CALL_LOG",
];
const PERM_SMS: &[&str] = &[
    "android.permission.READ_SMS",
    "android.permission.SEND_SMS",
    "android.permission.RECEIVE_SMS",
];
const PERM_NOTIFICATIONS: &[&str] = &["android.permission.POST_NOTIFICATIONS"];

/// What each app may ask for, and why (Settings › Permissions): the row's id, its words, Android's permissions.
fn needs(f: Flavour) -> Vec<(&'static str, String, String, &'static [&'static str])> {
    let mut out = vec![(
        "contacts",
        w("plenty_perm_contacts"),
        w("plenty_perm_contacts_why"),
        PERM_CONTACTS,
    )];
    if f.calls() {
        out.push((
            "phone",
            w("plenty_perm_phone"),
            w("plenty_perm_phone_why"),
            PERM_PHONE,
        ));
        out.push((
            "call_log",
            w("plenty_perm_call_log"),
            w("plenty_perm_call_log_why"),
            PERM_CALL_LOG,
        ));
    }
    if f.texting() {
        out.push(("sms", w("talk_perm_sms"), w("talk_perm_sms_why"), PERM_SMS));
    }
    out.push((
        "notifications",
        w("plenty_perm_notifications"),
        w("talk_perm_notifications_why"),
        PERM_NOTIFICATIONS,
    ));
    out
}

/// Settings › Permissions: each thing the app may ask for, Allowed or Not allowed, then Android's own page.
fn permissions_page(f: Flavour, phone: &dyn AppPhone) -> plenty_ui::settings::Page {
    let list: Vec<plenty_ui::settings::Need> = needs(f)
        .into_iter()
        .map(|(id, title, why, perms)| plenty_ui::settings::Need {
            id,
            title,
            why,
            allowed: perms.iter().all(|p| phone.has_permission(p)),
        })
        .collect();
    plenty_ui::settings::permissions(&list, Vec::new())
}

/// A Permissions row tapped: Android's question when it isn't allowed, else the app's page in Android's settings.
/// False when it isn't one.
pub(crate) fn permission_tapped(f: Flavour, phone: &dyn AppPhone, id: &str) -> bool {
    let Some((_, _, _, perms)) = needs(f).into_iter().find(|n| n.0 == id) else {
        return false;
    };
    if perms.iter().all(|p| phone.has_permission(p)) {
        phone.open_system("app");
    } else {
        phone.ask(perms);
    }
    true
}

/// The person's look (Make it yours, Accessibility) on the window.
pub(crate) fn apply_look(win: &TalkWindow, u: &Ui) {
    let (bar, accent) = u.f.colours();
    apply_theme(
        win,
        &talk_logic::pages::shared(&u.k).choices,
        u.phone.phone_dark(),
        bar,
        accent,
    );
}

fn first_open_words(win: &TalkWindow, f: Flavour) {
    win.set_fo_title(f.name().into());
    win.set_fo_body(
        w(match f {
            Flavour::Talk => "talk_promise_talk",
            Flavour::Phone => "talk_promise_phone",
            Flavour::Messages => "talk_promise_messages",
            Flavour::Contacts => "talk_promise_contacts",
        })
        .into(),
    );
    win.set_fo_points(model(Vec::new()));
    win.set_fo_main(w("plenty_welcome_backup_no").into());
    win.set_fo_second(w("plenty_welcome_backup_yes").into());
    win.set_fo_third(w("plenty_core_join_connect").into());
    win.set_fo_link(w("plenty_core_privacy_link").into());
}

fn default_step_words(win: &TalkWindow, f: Flavour) {
    let (title, go) = match f {
        Flavour::Talk => ("talk_default_title_both", "talk_default_go_both"),
        Flavour::Phone => ("talk_default_title_phone", "talk_default_go_phone"),
        _ => ("talk_default_title_texts", "talk_default_go_texts"),
    };
    win.set_fo_title(w(title).into());
    win.set_fo_body(SharedString::new());
    let mut points = Vec::new();
    if f.calls() {
        points.push(Point {
            title: w("talk_calls").into(),
            body: w("talk_default_phone_line").into(),
        });
    }
    if f.texting() {
        points.push(Point {
            title: w("talk_messages").into(),
            body: w("talk_default_texts_line").into(),
        });
    }
    points.push(Point {
        title: SharedString::new(),
        body: w(if f == Flavour::Talk {
            "talk_default_twice"
        } else {
            "talk_default_once"
        })
        .into(),
    });
    win.set_fo_points(model(points));
    win.set_fo_main(w(go).into());
    win.set_fo_second(w("talk_not_now").into());
    win.set_fo_third(SharedString::new());
    win.set_fo_link(SharedString::new());
}

fn help_words(win: &TalkWindow, f: Flavour) {
    let app = f.short_name();
    win.set_fo_title(fill("talk_android_said_no_title", &[app]).into());
    win.set_fo_body(w("talk_android_said_no").into());
    let mut steps = vec![w("talk_android_step_1")];
    if f.calls() {
        steps.push(fill("talk_android_step_2", &[app]));
    }
    if f.texting() {
        steps.push(fill("talk_android_step_3", &[app]));
    }
    steps.push(w("talk_android_step_4"));
    win.set_fo_points(model(
        steps
            .into_iter()
            .enumerate()
            .map(|(i, s)| Point {
                title: format!("{}", i + 1).into(),
                body: s.into(),
            })
            .collect(),
    ));
    win.set_fo_main(w("talk_open_default_apps").into());
    win.set_fo_second(w("talk_not_now").into());
    win.set_fo_third(SharedString::new());
    win.set_fo_link(SharedString::new());
}

fn needs_roles(phone: &dyn AppPhone, f: Flavour) -> bool {
    (f.calls() && !phone.holds(Role::Dialer)) || (f.texting() && !phone.holds(Role::Sms))
}

fn ask_next_role(phone: &dyn AppPhone, f: Flavour) -> bool {
    if f.calls() && !phone.holds(Role::Dialer) {
        phone.ask_role(Role::Dialer);
        return true;
    }
    if f.texting() && !phone.holds(Role::Sms) {
        phone.ask_role(Role::Sms);
        return true;
    }
    false
}

fn reload(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    load_contacts(phone, u);
    if u.f.calls() {
        load_calls(phone, u);
    }
    if u.f.texting() {
        load_conversations(phone, u);
    }
    show_tab(win, phone, u);
}

fn save(phone: &dyn AppPhone, u: &mut Ui) {
    if u.k.save().is_err() {
        phone.log("kept: couldn't save");
    }
}

// ---------------------------------------------------------------- Plenty Connect's join screen

/// The join screen for a link, the person it was made for and where the join is.
fn show_join(
    win: &TalkWindow,
    link: &plenty_sync::link::JoinLink,
    person: Option<&str>,
    state: &plenty_ui::join::State,
) {
    let v = plenty_ui::join::view(
        link.home.as_deref(),
        link.away.as_deref(),
        link.fingerprint.is_some(),
        person,
        state,
    );
    win.set_j_bar(w("plenty_connect").into());
    win.set_j_title(v.title.into());
    win.set_j_house(v.house.into());
    win.set_j_text(v.text.into());
    win.set_j_home_label(v.home.0.into());
    win.set_j_home(v.home.1.into());
    win.set_j_away_label(v.away.0.into());
    win.set_j_away(v.away.1.into());
    win.set_j_checked(v.checked_line.into());
    win.set_j_hint(v.name_hint.into());
    win.set_j_note(v.name_note.into());
    win.set_j_locked(v.locked_name.is_some());
    if let Some(n) = v.locked_name {
        win.set_j_name(n.into());
    }
    win.set_j_show_name(v.show_name);
    win.set_j_button(v.button.into());
    win.set_j_enabled(v.enabled);
    win.set_j_busy(matches!(
        state,
        plenty_ui::join::State::Joining | plenty_ui::join::State::Checking
    ));
    win.set_j_status(v.status.into());
}

/// A join link the app was opened with: the join screen, with the household's name asked of the server away from
/// the screen. A link that isn't one says so.
fn start_join(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, text: &str) {
    // a pasted message with words round the link is read too (Plenty Core 0.33.0's JoinLink::read)
    let Some(link) = plenty_sync::link::JoinLink::read(text) else {
        win.set_undo_label(SharedString::new());
        win.set_message(w("plenty_connect_bad_link").into());
        return;
    };
    show_join_screen(win, phone, u, link);
}

/// Join Plenty Connect (Plenty Core 0.34.0's one join flow and join runner), from first open and Settings › Plenty
/// Connect: "Use Plenty Connect?" when another Plenty app here is joined, else Scan the QR code and Paste a join link.
/// The page stays up with the loading bar until the first round has brought your things down, then Got it, then the
/// app's home (never first open again). On an app that's joined already, its Plenty Connect page (TALK-02).
pub(crate) fn open_join(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui) {
    let mut syncs = vec![w("talk_syncs_contacts")];
    if u.f.calls() {
        syncs.push(w("talk_syncs_calls"));
    }
    if u.f.texting() {
        syncs.push(w("talk_syncs_texts"));
    }
    let home: Box<dyn Fn()> = Box::new(|| {
        more::with_app(|win, phone, u| after_join(win, phone, u));
    });
    let page: Box<dyn Fn()> = Box::new(|| {
        more::with_app(|win, phone, u| after_join(win, phone, u));
    });
    if let Some(host) = phone.join_host(u.f.name(), syncs, home, page) {
        join_open(win, host);
    }
}

/// The app's join screen for a link: the household's name asked of the server away from the screen.
fn show_join_screen(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    link: plenty_sync::link::JoinLink,
) {
    u.join_link = Some(link.clone());
    show_join(win, &link, None, &plenty_ui::join::State::Checking);
    win.set_screen(screen::JOIN);
    let weak = win.as_weak();
    let shown = link.clone();
    phone.join_preview(
        &link,
        Box::new(move |house, person| {
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = weak.upgrade() {
                    show_join(
                        &win,
                        &shown,
                        person.as_deref(),
                        &plenty_ui::join::State::Ready { house },
                    );
                }
            });
        }),
    );
}

/// Help: this app's questions, then the family's (Plenty Core 0.33.0's HelpScreen), More help on the web and Send
/// feedback.
pub(crate) fn open_help(win: &TalkWindow, u: &Ui) {
    let mut own: Vec<(String, String)> = Vec::new();
    for (q, a, here) in [
        ("talk_help_q_default", "talk_help_a_default", true),
        ("talk_help_q_old", "talk_help_a_old", true),
        (
            "talk_help_q_scam",
            "talk_help_a_scam",
            u.f != Flavour::Contacts,
        ),
        (
            "talk_help_q_voicemail",
            "talk_help_a_voicemail",
            u.f.calls(),
        ),
    ] {
        if here {
            own.push((w(q), w(a)));
        }
    }
    let items: Vec<HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(model(items));
    win.set_screen(screen::HELP_PAGE);
}

/// A word (for closures where `w` is the window).
fn w_text(key: &str) -> String {
    w(key)
}

/// More help on the web: the app's page on plentysoftware.org (never GitHub).
fn help_web_page() -> String {
    plenty_ui::help::web_page(&plenty_ui::settings::App {
        help_page: Some("https://github.com/plentysoftware/plenty-talk#help".into()),
        ..talk_logic::pages::app(Flavour::Talk)
    })
}

/// The join screen's Join (or "Yes, use Plenty Connect"): joins with the link on screen, with the name typed.
fn press_join(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let Some(link) = u.join_link.clone() else {
        return;
    };
    let name = win.get_j_name().trim().to_string();
    let given = (!win.get_j_locked() && !name.is_empty()).then_some(name);
    show_join(win, &link, None, &plenty_ui::join::State::Joining);
    let weak = win.as_weak();
    let shown = link.clone();
    phone.join(
        link,
        given,
        Box::new(move |result| {
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = weak.upgrade() {
                    let state = match result {
                        Ok(house) => plenty_ui::join::State::Joined { house },
                        Err(e) if e.is_empty() => {
                            plenty_ui::join::State::Failed(w("plenty_connect_failed"))
                        }
                        Err(e) => plenty_ui::join::State::Failed(e),
                    };
                    show_join(&win, &shown, None, &state);
                }
            });
        }),
    );
}

/// Off the join screen (back, or Got it once joined): Settings › Plenty Connect for someone already using the app;
/// joining at the very start counts as first open's choice, so the app opens as it would after first open.
fn after_join(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    u.more.from_first = false;
    if u.k.opened {
        reload(win, phone, u);
        u.settings_stack = vec![plenty_ui::settings::ids::CONNECT.into()];
        show_settings(win, u);
        return;
    }
    u.k.opened = true;
    save(phone, u);
    if needs_roles(phone, u.f) {
        default_step_words(win, u.f);
        win.set_screen(screen::DEFAULT);
    } else {
        reload(win, phone, u);
        win.set_screen(screen::TABS);
    }
}

/// Where the app was asked to open, on start or while it was open (Android's new intent): `call` (the call
/// notification), `calls` (the missed-call notification), `dial:<number>` (a `tel:` link: the dialpad with the
/// number, as 0.20.4's), `text:<number>` and a new line and words (an `sms:`/`smsto:` link or a new text's
/// notification: that conversation, the words in its box), `share:<words>` (words shared to the app: a new text
/// with them), `share_picture:<address>` (a picture shared to the app: a new picture message), or a join link.
pub(crate) fn go_to(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, place: &str) {
    if place == "call" {
        u.before_call = win.get_screen().clamp(screen::TABS, screen::CONTACT);
        refresh_calls(win, phone, u);
        win.set_screen(screen::CALL);
    } else if place == "calls" {
        if let Some(i) = u.tabs.iter().position(|t| *t == TalkTab::Calls) {
            win.set_tab(i as i32);
            reload(win, phone, u);
            win.set_screen(screen::TABS);
        }
    } else if let Some(n) = place.strip_prefix("dial:") {
        if u.f.calls() {
            u.dial = talk::numbers::dialable(n);
            show_dialpad(win, u);
            u.before_sub = screen::TABS;
            win.set_screen(screen::DIALPAD);
        }
    } else if let Some(rest) = place.strip_prefix("text:") {
        let (n, words) = rest.split_once('\n').unwrap_or((rest, ""));
        if u.f.texting() && !n.trim().is_empty() {
            if u.convs.is_empty() {
                load_conversations(phone, u);
            }
            if !words.is_empty() {
                u.more.forward = Some(words.to_string());
            }
            text_number(win, phone, u, n);
        }
    } else if let Some(uri) = place.strip_prefix("share_picture:") {
        // a picture shared to the app: read while Android lets it be, then a conversation chosen for it
        if u.f.texting() {
            match phone.read_bytes(uri, 32 * 1024 * 1024) {
                Some(bytes) if !bytes.is_empty() => {
                    u.more.forward_picture = Some(bytes);
                    lists::open(win, phone, u, talk_logic::lists::kind::NEW_CONVERSATION, "");
                }
                _ => {
                    win.set_undo_label(SharedString::new());
                    win.set_message(w("talk_picture_unreadable").into());
                }
            }
        }
    } else if let Some(words) = place.strip_prefix("share:") {
        if u.f.texting() {
            u.more.forward = Some(words.to_string());
            lists::open(win, phone, u, talk_logic::lists::kind::NEW_CONVERSATION, "");
        }
    } else if let Some(link) = place.strip_prefix(JOIN_PLACE) {
        start_join(win, phone, u, link);
    }
}

/// A conversation, a person or a list is opening: on a tablet or sideways it shows beside the tabs when it's opened
/// from them, or from something already beside them (a conversation's details, a person's timeline, Edit contact
/// saved); anything opened from Settings fills the screen.
pub(crate) fn mark_beside(win: &TalkWindow) {
    let from = win.get_screen();
    win.set_from_tabs(
        from == screen::TABS
            || (win.get_from_tabs()
                && matches!(
                    from,
                    screen::CONVERSATION | screen::CONTACT | screen::LIST | screen::EDIT
                )),
    );
}

/// Calls voicemail: its number when the carrier gives one, else the phone's own voicemail, Android finding the
/// number (as 0.20.4: the Pixel's carrier gives apps no number, and Call voicemail did nothing).
pub(crate) fn call_voicemail(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let n = phone.voicemail();
    if !n.is_empty() {
        call(win, phone, u, &n);
    } else if !phone.place_call("voicemail:") {
        win.set_undo_label(SharedString::new());
        win.set_message(w("talk_voicemail_cant_call").into());
    }
}

/// Opens the conversation with a number (a new one when there's none yet).
pub(crate) fn text_number(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, n: &str) {
    let found = u
        .convs
        .iter()
        .find(|c| c.numbers.iter().any(|x| talk::numbers::same(x, n)))
        .cloned();
    let c = found.unwrap_or(Conversation {
        thread: 0,
        numbers: vec![n.to_string()],
        ..Conversation::default()
    });
    open_conversation(win, phone, u, c);
}

/// The app came back to the front: a new intent (a link, a notification, a share while it was open) is followed.
pub(crate) fn resumed() {
    more::with_app(|win, phone, u| {
        if let Some(Some(place)) = phone.new_opening() {
            if u.k.opened {
                go_to(win, phone, u, &place);
                return;
            }
        }
        // back from Android's question or its settings: a permission may have changed what the lists can show
        if u.k.opened && win.get_screen() == screen::TABS {
            reload(win, phone, u);
        }
    });
}

/// Starts the app on its window. `opened`: where it was asked to open (see [`go_to`]).
pub fn run(win: &TalkWindow, phone: Rc<dyn AppPhone>, opened: Option<String>) {
    let f = Flavour::from_package(&phone.package());
    let (bar, accent) = f.colours();
    let choices = plenty_ui::theme::Choices::default();
    apply_theme(win, &choices, true, bar, accent);
    let dir = phone
        .files()
        .unwrap_or_else(std::env::temp_dir)
        .join("talk");
    let mut k = Kept::load(&dir);
    if let Some(app) = phone.app_dir() {
        let rep = talk_logic::takeover::run(&app, &mut k, phone.now());
        phone.log(&format!(
            "takeover: {} settings, {} notes, {} private",
            rep.settings, rep.notes, rep.private
        ));
    }
    // a joined app is past first open, whatever an older copy of the state file says (TALK-01)
    if !k.opened && phone.joined() {
        k.opened = true;
        let _ = k.save();
        phone.log("start: joined, so first open is done");
    }
    let hidden: Vec<TalkTab> = k
        .get(talk::settings::MAIN, "talk_hidden_tabs")
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|x| x.as_str().and_then(TalkTab::from_name))
        .collect();
    let tabs = f.shown_tabs(&hidden);
    let start = f.start_tab(Some(k.text("talk_start_tab").as_str()), None, &hidden);
    let u = Rc::new(RefCell::new(Ui {
        f,
        k,
        contacts: Vec::new(),
        colours: Default::default(),
        shown_contacts: Vec::new(),
        lines: Vec::new(),
        convs: Vec::new(),
        thread: None,
        person: None,
        dial: String::new(),
        pending: None,
        before_call: screen::TABS,
        before_sub: screen::TABS,
        settings_stack: Vec::new(),
        settings_rows: Vec::new(),
        tabs: tabs.clone(),
        ringing_shown: None,
        over_lock: false,
        more: more::More::default(),
        join_link: None,
        call_keys: Vec::new(),
        call_main: String::new(),
        phone: phone.clone(),
    }));
    // the person's own look (Make it yours, Accessibility), as 0.20.4 kept it
    apply_look(win, &u.borrow());
    // what new texts' notifications show on a locked phone
    phone.lock_screen(&talk_logic::pages::lock_screen(&u.borrow().k));
    win.set_app_name(f.name().into());
    win.set_app_colour(col(bar));
    let logo: &[u8] = match f {
        Flavour::Talk => include_bytes!("../ui/logos/talk.svg"),
        Flavour::Phone => include_bytes!("../ui/logos/phone.svg"),
        Flavour::Messages => include_bytes!("../ui/logos/messages.svg"),
        Flavour::Contacts => include_bytes!("../ui/logos/contacts.svg"),
    };
    win.set_logo(slint::Image::load_from_svg_data(logo).unwrap_or_default());
    let icon = |n: &str| {
        slint::Image::load_from_svg_data(plenty_ui::icons::svg(n).unwrap_or_default())
            .unwrap_or_default()
    };
    win.set_tabs(model(
        tabs.iter()
            .map(|t| match t {
                TalkTab::Calls => Tab {
                    label: w("talk_calls").into(),
                    icon: icon("call"),
                    action: false,
                },
                TalkTab::Messages => Tab {
                    label: w("talk_messages").into(),
                    icon: icon("message"),
                    action: false,
                },
                TalkTab::Contacts => Tab {
                    label: w("talk_contacts").into(),
                    icon: icon("person"),
                    action: false,
                },
            })
            .collect(),
    ));
    win.set_tab(
        start
            .and_then(|s| tabs.iter().position(|t| *t == s))
            .unwrap_or(0) as i32,
    );
    for (set, key) in [
        (
            TalkWindow::set_w_settings as fn(&TalkWindow, SharedString),
            "settings",
        ),
        (TalkWindow::set_w_send, "talk_send"),
        (TalkWindow::set_w_call, "talk_call"),
        (TalkWindow::set_w_text, "talk_text"),
        (TalkWindow::set_w_dialpad, "talk_dialpad"),
        (TalkWindow::set_w_needs_you, "talk_needs_you"),
        (TalkWindow::set_w_pin, "talk_pin"),
        (TalkWindow::set_w_answer, "talk_answer"),
        (TalkWindow::set_w_decline, "talk_decline"),
        (TalkWindow::set_w_end, "talk_end_call"),
        (TalkWindow::set_w_silence, "talk_silence"),
        (TalkWindow::set_w_hide_keypad, "talk_hide_keypad"),
        (TalkWindow::set_w_choose_call, "talk_choose_call"),
        (
            TalkWindow::set_w_choose_conversation,
            "talk_choose_conversation",
        ),
        (TalkWindow::set_w_choose_person, "talk_choose_person"),
        (TalkWindow::set_w_reply_with_text, "talk_reply_with_text"),
        (TalkWindow::set_w_mute, "talk_mute"),
        (TalkWindow::set_w_speaker, "talk_speaker"),
        (TalkWindow::set_w_cancel, "cancel"),
        (TalkWindow::set_w_ok, "ok"),
        (TalkWindow::set_w_close, "plenty_core_close"),
        (TalkWindow::set_ask_add, "talk_add_to_call"),
        (TalkWindow::set_ask_swap, "talk_hold_and_call"),
        (TalkWindow::set_w_back, "plenty_core_back"),
        (TalkWindow::set_w_dial_one, "talk_dial_one_spoken"),
        (TalkWindow::set_w_schedule, "talk_schedule"),
        (TalkWindow::set_w_colour, "talk_colour"),
        (TalkWindow::set_w_details, "talk_details"),
        (TalkWindow::set_w_picture, "talk_picture"),
        (TalkWindow::set_w_add_picture, "talk_add_picture"),
        (TalkWindow::set_w_see_everything, "talk_see_everything"),
        (TalkWindow::set_w_email, "talk_email"),
        (TalkWindow::set_w_more, "talk_more"),
        (TalkWindow::set_w_share_qr, "talk_share_qr"),
    ] {
        set(win, w(key).into());
    }
    win.set_w_voicemail(if f.calls() {
        w("talk_voicemail").into()
    } else {
        SharedString::new()
    });
    win.set_w_back_to_app(fill("talk_back_to_app", &[f.short_name()]).into());
    win.set_w_emergency_mark(plenty_ui::people::mark_label().into());

    // where it starts
    {
        let Ok(mut s) = u.try_borrow_mut() else {
            return;
        };
        if !s.k.opened {
            first_open_words(win, f);
            win.set_screen(screen::FIRST);
        } else if !s.k.asked_default && needs_roles(phone.as_ref(), f) {
            default_step_words(win, f);
            win.set_screen(screen::DEFAULT);
        } else {
            reload(win, phone.as_ref(), &mut s);
            win.set_screen(screen::TABS);
            if s.k.on("open_dial_pad_at_launch") && f.calls() {
                show_dialpad(win, &s);
                win.set_screen(screen::DIALPAD);
            }
        }
        if let Some(place) = opened.as_deref() {
            if s.k.opened {
                go_to(win, phone.as_ref(), &mut s, place);
            } else if let Some(link) = place.strip_prefix(JOIN_PLACE) {
                start_join(win, phone.as_ref(), &mut s, link);
            }
        }
    }
    // Hide from screenshots, the scheduled texts set again, App lock
    {
        let (get, put) = (u.clone(), u.clone());
        let p2 = phone.clone();
        let p3 = phone.clone();
        let ww = win.as_weak();
        wire_lock(
            win,
            move || {
                get.try_borrow()
                    .map(|s| talk_logic::pages::lock(&s.k))
                    .unwrap_or_default()
            },
            move |lock, outcome| {
                let Ok(mut s) = put.try_borrow_mut() else {
                    return;
                };
                talk_logic::pages::keep_lock(&mut s.k, &lock);
                save(p2.as_ref(), &mut s);
                if let Some(win) = ww.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_undo_label(SharedString::new());
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == screen::SETTINGS {
                        show_settings(&win, &mut s);
                    }
                }
            },
            move |then| p3.ask_fingerprint(then),
        );
        if let Ok(mut s) = u.try_borrow_mut() {
            people::start(win, phone.as_ref(), &mut s);
        }
    }

    more::wire(win, phone.clone(), u.clone());
    wire(win, phone, u);
    // a round that ended (in the background, Sync now, another app's door): what's kept is read again and the lists
    // and the Plenty Connect page drawn again (TALK-07)
    plenty_sync::state::watch(Box::new(|_dir, _state| {
        let _ = slint::invoke_from_event_loop(|| {
            more::with_app(|win, phone, u| {
                save(phone, u);
                match win.get_screen() {
                    screen::TABS => reload(win, phone, u),
                    screen::SETTINGS => show_settings(win, u),
                    _ => {}
                }
            });
        });
    }));
}

fn wire(win: &TalkWindow, phone: Rc<dyn AppPhone>, u: Shared) {
    let ww = win.as_weak();
    macro_rules! with {
        (|$w:ident, $p:ident, $s:ident| $body:block) => {{
            let ww = ww.clone();
            let phone = phone.clone();
            let u = u.clone();
            move || {
                let (Some($w), Ok(mut $s)) = (ww.upgrade(), u.try_borrow_mut()) else {
                    return;
                };
                let $p: &dyn AppPhone = phone.as_ref();
                let _ = &$p;
                $body
            }
        }};
    }
    macro_rules! with1 {
        (|$w:ident, $p:ident, $s:ident, $a:ident: $t:ty| $body:block) => {{
            let ww = ww.clone();
            let phone = phone.clone();
            let u = u.clone();
            move |$a: $t| {
                let (Some($w), Ok(mut $s)) = (ww.upgrade(), u.try_borrow_mut()) else {
                    return;
                };
                let $p: &dyn AppPhone = phone.as_ref();
                let _ = &$p;
                $body
            }
        }};
    }

    // first open, the default-app step and its help
    win.on_fo_main_pressed(with!(|w, p, s| {
        match w.get_screen() {
            screen::FIRST => {
                s.k.opened = true;
                save(p, &mut s);
                if needs_roles(p, s.f) {
                    default_step_words(&w, s.f);
                    w.set_screen(screen::DEFAULT);
                } else {
                    reload(&w, p, &mut s);
                    w.set_screen(screen::TABS);
                }
            }
            screen::DEFAULT => {
                s.k.asked_default = true;
                save(p, &mut s);
                ask_next_role(p, s.f);
                reload(&w, p, &mut s);
                w.set_screen(screen::TABS);
            }
            _ => {
                p.open_default_apps();
                w.set_screen(screen::TABS);
            }
        }
    }));
    win.on_fo_second_pressed(with!(|w, p, s| {
        if w.get_screen() == screen::FIRST {
            // Bring in a backup: Settings › Your data, and Back comes back here (it went to the tabs)
            s.more.from_first = true;
            reload(&w, p, &mut s);
            s.settings_stack = vec![plenty_ui::settings::ids::YOUR_DATA.into()];
            show_settings(&w, &mut s);
            return;
        }
        s.k.asked_default = true;
        save(p, &mut s);
        reload(&w, p, &mut s);
        w.set_screen(screen::TABS);
    }));
    win.on_fo_third_pressed(with!(|w, p, s| {
        // Join Plenty Connect: Plenty Core's one join flow, over first open (Back closes it, back here)
        open_join(&w, p, &s);
    }));
    win.on_fo_link_pressed(with!(|w, p, s| {
        let _ = (&w, &s);
        p.open_link(PRIVACY);
    }));

    // Help's More help on the web, and Send feedback's Email it and Report on GitHub
    win.on_help_web(with!(|w, p, s| {
        let _ = (&w, &s);
        p.open_link(&help_web_page());
    }));
    win.on_feedback_send(move |email: bool, message: SharedString, details: bool| {
        more::with_app(|w, p, s| {
            let app = talk_logic::pages::app(s.f);
            let form = plenty_ui::feedback::Form::new(&app, &p.feedback_details());
            let link = if email {
                form.email(message.as_str(), details)
            } else {
                form.github(message.as_str(), details)
            };
            match link {
                Some(l) => p.open_link(&l),
                None => {
                    w.set_undo_label(SharedString::new());
                    w.set_message(w_text("plenty_core_feedback_empty").into());
                }
            }
        });
    });

    // the join screen (a plentyconnect://join link)
    win.on_join_back(with!(|w, p, s| {
        s.join_link = None;
        after_join(&w, p, &mut s);
    }));
    win.on_join_pressed(with!(|w, p, s| {
        if w.get_j_button() == plenty_ui::words::word("plenty_got_it") {
            s.join_link = None;
            after_join(&w, p, &mut s);
            return;
        }
        press_join(&w, p, &mut s);
    }));

    // the tabs
    win.on_tab_chosen(with1!(|w, p, s, i: i32| {
        w.set_tab(i);
        w.set_search(SharedString::new());
        w.set_chip(0);
        show_tab(&w, p, &s);
    }));
    win.on_searched(with1!(|w, p, s, _t: SharedString| {
        show_tab(&w, p, &s);
    }));
    win.on_chip_chosen(with1!(|w, p, s, i: i32| {
        w.set_chip(i);
        show_tab(&w, p, &s);
    }));
    win.on_open_settings(with!(|w, p, s| {
        let _ = p;
        s.settings_stack.clear();
        show_settings(&w, &mut s);
    }));
    win.on_open_voicemail(with!(|w, p, s| {
        lists::open(&w, p, &mut s, talk_logic::lists::kind::VOICEMAIL, "");
    }));
    win.on_off_pressed(with!(|w, p, s| {
        let _ = &w;
        if w.get_tab_kind() == 2 && !p.has_permission(READ_CONTACTS) {
            p.ask(PERM_CONTACTS);
            return;
        }
        if !ask_next_role(p, s.f) {
            help_words(&w, s.f);
            w.set_screen(screen::HELP);
        }
    }));
    win.on_main_pressed(with!(|w, p, s| {
        match w.get_tab_kind() {
            0 => {
                show_dialpad(&w, &s);
                s.before_sub = screen::TABS;
                w.set_screen(screen::DIALPAD);
            }
            2 => more::open_edit(&w, p, &mut s, None),
            _ => lists::open(&w, p, &mut s, talk_logic::lists::kind::NEW_CONVERSATION, ""),
        }
    }));
    win.on_empty_pressed(with!(|w, p, s| {
        let _ = p;
        if w.get_tab_kind() == 0 {
            show_dialpad(&w, &s);
            s.before_sub = screen::TABS;
            w.set_screen(screen::DIALPAD);
        } else if w.get_tab_kind() == 2 {
            more::open_edit(&w, p, &mut s, None);
        } else {
            lists::open(&w, p, &mut s, talk_logic::lists::kind::NEW_CONVERSATION, "");
        }
    }));
    win.on_call_tapped(with1!(|w, p, s, i: i32| {
        // a line opens its details (each call and its note); the call button beside it calls back
        let Some(at) = call_indexes(&s, &w).get(i as usize).copied() else {
            return;
        };
        lists::open(
            &w,
            p,
            &mut s,
            talk_logic::lists::kind::CALL_DETAILS,
            &at.to_string(),
        );
    }));
    win.on_call_back(with1!(|w, p, s, i: i32| {
        let at = call_indexes(&s, &w).get(i as usize).copied();
        let n = at
            .and_then(|a| s.lines.get(a))
            .and_then(|g| g.first())
            .map(|c| c.number.clone());
        if let Some(n) = n {
            call(&w, p, &mut s, &n);
        }
    }));
    win.on_need_acted(with1!(|w, p, s, i: i32| {
        let n = talk::calls::needs_you(&s.lines, &[], p.now())
            .into_iter()
            .filter_map(|n| match n {
                talk::calls::Need::Call(g, _) => g.first().map(|c| c.number.clone()),
                talk::calls::Need::Text(_) => None,
            })
            .nth(i as usize);
        if let Some(n) = n {
            call(&w, p, &mut s, &n);
        }
    }));
    win.on_conversation_tapped(with1!(|w, p, s, i: i32| {
        let c = conv_indexes(&s, &w)
            .get(i as usize)
            .and_then(|at| s.convs.get(*at))
            .cloned();
        if let Some(c) = c {
            open_conversation(&w, p, &mut s, c);
        }
    }));
    win.on_open_archive(with!(|w, p, s| {
        lists::open(&w, p, &mut s, talk_logic::lists::kind::ARCHIVED, "");
    }));
    win.on_contact_tapped(with1!(|w, p, s, i: i32| {
        let _ = p;
        let idx = contact_indexes(&s, &w);
        s.shown_contacts = idx.clone();
        if let Some(c) = idx.get(i as usize).copied() {
            // 0.20.4's Tapping a contact: open their page, call them, or edit them
            let number = s
                .contacts
                .get(c)
                .and_then(|pc| pc.contact.phones.first())
                .map(|x| x.value.clone());
            match (talk_logic::pages::contact_tap(&s.k), number) {
                (talk::settings::ON_CLICK_CALL_CONTACT, Some(n)) if s.f.calls() => {
                    call(&w, p, &mut s, &n);
                }
                (talk::settings::ON_CLICK_EDIT_CONTACT, _) => {
                    s.person = Some(c);
                    more::open_edit(&w, p, &mut s, Some(c));
                }
                _ => open_person(&w, p, &mut s, c),
            }
        }
    }));
    let pin_tap = with1!(|w, p, s, i: i32| {
        let n = s
            .contacts
            .iter()
            .filter(|c| c.contact.starred)
            .nth(i as usize)
            .and_then(|c| c.contact.phones.first())
            .map(|ph| ph.value.clone());
        if let Some(n) = n {
            call(&w, p, &mut s, &n);
        }
    });
    win.on_pinned_tapped(pin_tap);
    win.on_pinned_held(with1!(|w, p, s, i: i32| {
        let idx: Option<usize> = s
            .contacts
            .iter()
            .enumerate()
            .filter(|(_, c)| c.contact.starred)
            .nth(i as usize)
            .map(|(j, _)| j);
        if let Some(j) = idx {
            open_person(&w, p, &mut s, j);
        }
    }));
    // the + isn't shown until pinning from it (pick a contact) is built; a person's page pins them
    win.on_pin_add(with!(|w, p, s| {
        lists::open(&w, p, &mut s, talk_logic::lists::kind::PIN_PICK, "");
    }));

    // the dialpad
    win.on_dial_key(with1!(|w, p, s, d: SharedString| {
        let _ = p;
        s.dial.push_str(d.as_str());
        show_dialpad(&w, &s);
    }));
    win.on_dial_held(with1!(|w, p, s, d: SharedString| {
        match d.as_str() {
            "0" => {
                s.dial.push('+');
                show_dialpad(&w, &s);
            }
            "1" => call_voicemail(&w, p, &mut s),
            other => {
                // speed dial: a held key calls its number
                match talk_logic::lists::speed_dial_for(&s.k.text("speed_dial"), other) {
                    Some(n) => call(&w, p, &mut s, &n),
                    None => {
                        s.dial.push_str(other);
                        show_dialpad(&w, &s);
                    }
                }
            }
        }
    }));
    win.on_dial_delete(with!(|w, p, s| {
        let _ = p;
        s.dial.pop();
        show_dialpad(&w, &s);
    }));
    win.on_dial_clear(with!(|w, p, s| {
        let _ = p;
        s.dial.clear();
        show_dialpad(&w, &s);
    }));
    win.on_dial_call(with!(|w, p, s| {
        let n = s.dial.clone();
        call(&w, p, &mut s, &n);
    }));
    win.on_dial_match(with1!(|w, p, s, i: i32| {
        let n = w
            .get_dial_matches()
            .iter()
            .nth(i as usize)
            .map(|m| m.number.to_string());
        if let Some(n) = n {
            call(&w, p, &mut s, &n);
        }
    }));

    // a conversation
    win.on_bubble_tapped(with1!(|w, p, s, i: i32| {
        let _ = p;
        let Some(b) = w.get_bubbles().row_data(i as usize) else {
            return;
        };
        more::message_actions(&w, &mut s, b.key, b.text.to_string());
    }));
    win.on_schedule_pressed(with!(|w, p, s| {
        people::schedule_draft(&w, p, &mut s);
    }));
    win.on_send_pressed(with!(|w, p, s| {
        let body = w.get_draft().to_string();
        let to = s.thread.as_ref().and_then(|t| t.numbers.first().cloned());
        if let (Some(to), false) = (to, body.trim().is_empty()) {
            if p.send_text(&to, &body) {
                w.set_draft(SharedString::new());
                if let Some(t) = s.thread.clone() {
                    open_conversation(&w, p, &mut s, t);
                }
            }
        }
    }));
    win.on_quick_reply(with1!(|w, p, s, i: i32| {
        let _ = (p, &s);
        if let Some(q) = w.get_quick_replies().iter().nth(i as usize) {
            w.set_draft(q);
        }
    }));
    win.on_conv_call(with!(|w, p, s| {
        let n = s.thread.as_ref().and_then(|t| t.numbers.first().cloned());
        if let Some(n) = n {
            call(&w, p, &mut s, &n);
        }
    }));

    // a contact
    win.on_person_call(with!(|w, p, s| {
        let n = s
            .person
            .and_then(|i| s.contacts.get(i))
            .and_then(|c| c.contact.phones.first())
            .map(|x| x.value.clone());
        if let Some(n) = n {
            call(&w, p, &mut s, &n);
        }
    }));
    win.on_person_text(with!(|w, p, s| {
        let n = s
            .person
            .and_then(|i| s.contacts.get(i))
            .and_then(|c| c.contact.phones.first())
            .map(|x| x.value.clone());
        if let Some(n) = n {
            let found = s
                .convs
                .iter()
                .find(|c| c.numbers.iter().any(|x| talk::numbers::same(x, &n)))
                .cloned();
            let c = found.unwrap_or(Conversation {
                thread: 0,
                numbers: vec![n],
                ..Conversation::default()
            });
            open_conversation(&w, p, &mut s, c);
        }
    }));
    win.on_detail_tapped(with1!(|w, p, s, i: i32| {
        let a = w
            .get_details()
            .iter()
            .nth(i as usize)
            .map(|d| d.action.to_string())
            .unwrap_or_default();
        if let Some(n) = a.strip_prefix("call:") {
            call(&w, p, &mut s, n);
        } else if let Some(e) = a.strip_prefix("email:") {
            p.open_link(&format!("mailto:{e}"));
        } else {
            people::detail(&w, p, &mut s, &a);
        }
    }));
    // a contact's quick actions and its More menu (TALK-12): Edit and See everything are their own buttons' work
    // (run with nothing borrowed, as those handlers borrow the state themselves)
    {
        let ww = ww.clone();
        let phone = phone.clone();
        let u = u.clone();
        win.on_person_quick(move |id: SharedString| {
            let Some(w) = ww.upgrade() else {
                return;
            };
            match id.as_str() {
                "edit" => w.invoke_person_edit(),
                "timeline" => w.invoke_person_timeline(),
                id => {
                    let Ok(mut s) = u.try_borrow_mut() else {
                        return;
                    };
                    let p: &dyn AppPhone = phone.as_ref();
                    if id == "email" {
                        let e = s
                            .person
                            .and_then(|i| s.contacts.get(i))
                            .and_then(|c| c.contact.emails.first())
                            .map(|x| x.value.clone());
                        if let Some(e) = e {
                            p.open_link(&format!("mailto:{e}"));
                        }
                    } else {
                        people::detail(&w, p, &mut s, id);
                    }
                }
            }
        });
    }

    // the call screen and the bar
    win.on_call_answer(with!(|w, p, s| {
        let _ = (&w, &s);
        p.act("", "answer", "");
    }));
    win.on_call_decline(with!(|w, p, s| {
        let _ = (&w, &s);
        p.act("", "decline", "");
    }));
    win.on_call_silence(with!(|w, p, s| {
        let _ = (&w, &s);
        p.act("", "silence", "");
    }));
    win.on_call_end(with!(|w, p, s| {
        let _ = (&w, &s);
        p.act("", "end", "");
    }));
    win.on_bar_end(with!(|w, p, s| {
        let _ = (&w, &s);
        p.act("", "end", "");
    }));
    win.on_bar_mute(with!(|w, p, s| {
        let _ = &s;
        p.mute(!w.get_bar_muted());
    }));
    win.on_bar_speaker_pressed(with!(|w, p, s| {
        let _ = &s;
        p.route(if w.get_bar_speaker() {
            "earpiece"
        } else {
            "speaker"
        });
    }));
    win.on_bar_open(with!(|w, p, s| {
        let _ = p;
        s.before_call = w.get_screen();
        w.set_screen(screen::CALL);
    }));
    win.on_call_back_to_app(with!(|w, p, s| {
        show_tab(&w, p, &s);
        w.set_screen(s.before_call.clamp(screen::TABS, screen::CONTACT));
    }));
    win.on_call_key(with1!(|w, p, s, i: i32| {
        let now = p.calls_now();
        let Some(key) = s.call_keys.get(i as usize).copied() else {
            return;
        };
        match key {
            "mute" => p.mute(!now.muted),
            // the keypad over the call screen: each key a tone down the line (0.20.4's in-call dialpad)
            "keypad" => {
                w.set_call_pad_typed(SharedString::new());
                w.set_call_pad(true);
            }
            "speaker" => match talk_logic::answers::sound_places(&now) {
                // a Bluetooth or wired headset too: where the sound goes, chosen
                Some(places) => {
                    let ids: Vec<String> = places.iter().map(|x| x.0.clone()).collect();
                    shared_rows::choose(
                        &w,
                        &talk_logic::w("talk_sound_to"),
                        places.into_iter().map(|x| x.1).collect(),
                        move |_w, p, _s, i| {
                            if let Some(r) = ids.get(i) {
                                p.route(r);
                            }
                        },
                    );
                }
                None => p.route(if now.route == "speaker" {
                    "earpiece"
                } else {
                    "speaker"
                }),
            },
            "hold" => {
                let main = s.call_main.clone();
                let held = now
                    .calls
                    .iter()
                    .any(|c| c.id == main && c.state == "holding");
                p.act(&main, if held { "unhold" } else { "hold" }, "");
            }
            "add" => {
                s.dial.clear();
                show_dialpad(&w, &s);
                s.before_sub = screen::TABS;
                w.set_screen(screen::DIALPAD);
            }
            // two calls: the one on hold comes back and the other waits (Android swaps them); a group call that
            // lets it: its own swap
            "swap" => match now
                .calls
                .iter()
                .find(|c| c.state == "holding" && c.parent.is_empty())
            {
                Some(held) => {
                    p.act(&held.id, "unhold", "");
                }
                None => {
                    p.act("", "swap", "");
                }
            },
            "merge" => {
                p.act("", "merge", "");
            }
            "manage" => lists::open(&w, p, &mut s, talk_logic::lists::kind::CONFERENCE, ""),
            _ => {}
        }
    }));
    // the keypad on the call screen: a tone for each key, as long as it's held (a short press: a short tone)
    win.on_call_pad_key(with1!(|w, p, s, k: SharedString| {
        let typed = format!("{}{}", w.get_call_pad_typed(), k);
        w.set_call_pad_typed(typed.into());
        p.act("", "keydown", k.as_str());
        let phone = s.phone.clone();
        slint::Timer::single_shot(std::time::Duration::from_millis(180), move || {
            phone.act("", "keyup", "");
        });
    }));
    // Reply with a text on an incoming call: the call is declined and the reply chosen goes as a text
    win.on_call_reply(with!(|w, p, s| {
        let replies = lists::replies(&s);
        if replies.is_empty() {
            p.act("", "reply", "");
            return;
        }
        shared_rows::choose(
            &w,
            &talk_logic::w("talk_reply_with_text"),
            replies.clone(),
            move |_w, p, _s, i| {
                if let Some(r) = replies.get(i) {
                    p.act("", "reply", r);
                }
            },
        );
    }));
    win.on_ask_add_pressed(with!(|w, p, s| {
        w.set_ask_open(false);
        if let Some(n) = s.pending.take() {
            p.place_call(&talk::numbers::dialable(&n));
        }
    }));
    win.on_ask_swap_pressed(with!(|w, p, s| {
        w.set_ask_open(false);
        if let Some(n) = s.pending.take() {
            let (hold, place) = callbar::act(callbar::Choice::Swap);
            if hold {
                p.act("", "hold", "");
            }
            if place {
                p.place_call(&talk::numbers::dialable(&n));
            }
        }
    }));
    win.on_ask_cancel(with!(|w, p, s| {
        let _ = p;
        s.pending = None;
        w.set_ask_open(false);
    }));

    // Settings
    win.on_settings_searched(with1!(|w, p, s, t: SharedString| {
        let _ = p;
        settings_search(&w, &mut s, t.as_str());
    }));
    win.on_settings_back(with!(|w, p, s| {
        // opened from first open: Back from its page goes back to first open, unless the person joined or brought
        // a backup in there (then the app opens as after first open)
        if s.more.from_first && s.settings_stack.len() <= 1 {
            s.more.from_first = false;
            s.settings_stack.clear();
            if p.joined() || s.k.opened {
                s.k.opened = true;
                save(p, &mut s);
                if !s.k.asked_default && needs_roles(p, s.f) {
                    default_step_words(&w, s.f);
                    w.set_screen(screen::DEFAULT);
                } else {
                    reload(&w, p, &mut s);
                    w.set_screen(screen::TABS);
                }
            } else {
                first_open_words(&w, s.f);
                w.set_screen(screen::FIRST);
            }
            return;
        }
        if s.settings_stack.pop().is_some() {
            show_settings(&w, &mut s);
        } else {
            reload(&w, p, &mut s);
            w.set_screen(screen::TABS);
        }
    }));
    {
        let ww = ww.clone();
        let phone = phone.clone();
        let u = u.clone();
        win.on_settings_tapped(move |sec: i32, r: i32| {
            let (Some(w), Ok(mut s)) = (ww.upgrade(), u.try_borrow_mut()) else {
                return;
            };
            let _ = &phone;
            let row = s
                .settings_rows
                .get(sec as usize)
                .and_then(|x| x.get(r as usize))
                .cloned();
            match row.as_ref().map(|x| x.base().clone()) {
                Some(plenty_ui::settings::Row::Page { page, .. }) => {
                    s.settings_stack.push(page);
                    show_settings(&w, &mut s);
                }
                Some(plenty_ui::settings::Row::Action { id: "bin", .. }) => {
                    more::open_bin(&w, phone.as_ref(), &mut s);
                }
                // Your data › Transfer between devices: Plenty Core's page (it did nothing)
                Some(plenty_ui::settings::Row::Action { id: "move", .. }) => {
                    s.settings_stack.push("move".into());
                    show_settings(&w, &mut s);
                }
                Some(plenty_ui::settings::Row::Action { id, .. }) => {
                    more::settings_action(&w, phone.as_ref(), &mut s, id, r as usize);
                }
                Some(c @ plenty_ui::settings::Row::Choice { .. }) => {
                    shared_rows::open_choice(&w, &c);
                }
                // Make it yours' app colour and accent
                Some(plenty_ui::settings::Row::Colour {
                    title,
                    key,
                    palette,
                    chosen,
                    ..
                }) => {
                    // a swatch, not a person: Automatic and From the photo are a contact's (Contacts' Accent
                    // changed the contact being edited, not the app)
                    w.set_colour_for_person(false);
                    open_colour(&w, &title, key, &palette, chosen);
                }
                _ => {}
            }
        });
    }
    {
        let ww = ww.clone();
        let phone = phone.clone();
        let u = u.clone();
        win.on_settings_toggled(move |sec: i32, r: i32, on: bool| {
            let (Some(w), Ok(mut s)) = (ww.upgrade(), u.try_borrow_mut()) else {
                return;
            };
            let row = s
                .settings_rows
                .get(sec as usize)
                .and_then(|x| x.get(r as usize))
                .cloned();
            // Plenty Connect's What this app sends: a kind on or off, for every way this app syncs
            if let Some(kind) = row.as_ref().and_then(|r| r.sends_kind()) {
                talk_logic::sync::set_sends(&mut s.k, kind, on);
                save(phone.as_ref(), &mut s);
                show_settings(&w, &mut s);
                return;
            }
            if let Some(plenty_ui::settings::Row::Toggle { key, .. }) =
                row.as_ref().map(|x| x.base().clone())
            {
                if shared_rows::toggled(&w, phone.as_ref(), key, on) {
                    return;
                }
                if key == talk_logic::pages::SECURE_SCREEN {
                    phone.secure_screen(on);
                }
                let f = s.f;
                if talk_logic::pages::toggled(f, &mut s.k, key, on) {
                    save(phone.as_ref(), &mut s);
                } else if talk_logic::pages::set_shared(
                    &mut s.k,
                    key,
                    &plenty_ui::settings::Value::Bool(on),
                ) {
                    // Make it yours and Accessibility's switches, kept as 0.20.4 kept them
                    save(phone.as_ref(), &mut s);
                    apply_look(&w, &s);
                }
                show_settings(&w, &mut s);
            }
        });
    }

    // the shared pages' dialogs: pairing, a choice, a password
    win.on_qr_closed(shared_rows::code_closed);
    win.on_check_answered(with1!(|w, p, s, yes: bool| {
        shared_rows::check_answered(&w, p, &mut s, yes);
    }));
    win.on_chose(with1!(|w, p, s, i: i32| {
        shared_rows::chose(&w, p, &mut s, i);
    }));
    win.on_pw_done(with1!(|w, p, s, text: SharedString| {
        let _ = &s;
        shared_rows::password_done(&w, p, &text);
    }));
    win.on_pw_cancelled(with!(|w, p, s| {
        shared_rows::password_cancelled(&w, p, &mut s);
    }));

    // Back from a sub-screen
    win.on_sub_back(with!(|w, p, s| {
        match w.get_screen() {
            screen::HELP => w.set_screen(screen::TABS),
            screen::BIN => show_settings(&w, &mut s),
            screen::DIALPAD => {
                s.dial.clear();
                w.set_screen(s.before_sub.max(screen::TABS));
            }
            _ => {
                show_tab(&w, p, &s);
                w.set_screen(screen::TABS);
            }
        }
    }));

    // every second: the calls (the bar, ringing, the running time)
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_secs(1),
        with!(|w, p, s| {
            refresh_calls(&w, p, &mut s);
        }),
    );
    std::mem::forget(timer);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_times() {
        // 16 December 2026, 9:30 am in Brisbane (UTC+10)
        let at = 1_797_377_400_000;
        let offset = 10 * 3_600_000;
        let (_, y, m, d) = civil(at + offset);
        assert_eq!((y, m, d), (2026, 12, 16));
        assert_eq!(time_label(at, offset), "9:30 am");
        assert_eq!(day_label(at, at, offset), "Today");
        assert_eq!(day_label(at - 86_400_000, at, offset), "Yesterday");
        assert_eq!(day_label(at - 2 * 86_400_000, at, offset), "14 Dec");
        assert_eq!(time_label(at + 3 * 3_600_000, offset), "12:30 pm");
    }

    #[test]
    fn the_window_starts_on_a_computer() {
        let Ok(win) = TalkWindow::new() else {
            // no screen on this computer: nothing to check
            return;
        };
        run(&win, Rc::new(NoPhone), None);
        assert_eq!(win.get_app_name(), "Plenty Talk");
    }
}
