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

use plenty_shell::permission::{Need, State as NeedState};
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
// the one centred menu, opened from Rust (0.24.0: every ⋮ and hold): `open_centred`
plenty_ui::menu_glue!(TalkWindow);
// Choose what to export or import (Plenty Core 0.34.6): `open_choose`, `close_choose`
plenty_ui::choose_glue!(TalkWindow);
// Rust's one dialog over everything (Plenty Core 0.34.3; Talk from 0.24.9): `open_confirm`, and the screenshot notice
// (`open_screenshot_notice`, `watch_for_screenshots`, Plenty Core 0.34.7)
plenty_ui::ask_glue!(TalkWindow);
// thousands at once on a thread of their own, saying how far they've got (Plenty Core 0.34.7): `run_bulk`
plenty_ui::bulk_glue!(TalkWindow);
// the share menu and the QR code over everything (Plenty Core 0.34.7): `open_share`, `open_qr`
plenty_ui::share_menu_glue!(TalkWindow);

#[cfg(target_os = "android")]
mod backups;
mod birthdays;
mod bulk;
mod call_later;
mod card_scan;
mod card_send;
mod frame;
mod household;
mod lists;
mod media;
mod menus;
mod more;
mod my_card;
mod nav;
mod news;
mod people;
mod reach;
mod record;
mod selecting;
mod send_settings;
mod shared_rows;
mod stats;
mod storage;
mod typing;
mod voice;
mod widget_look;

#[cfg(target_os = "android")]
mod android;

/// What the screens ask of the phone (the shell on Android).
/// What [`AppPhone::lookup_names`] hands back: each number asked, with Android's name for it.
pub type NamesThen = Box<dyn FnOnce(Vec<(String, Option<String>)>) + Send>;

/// What a join answers, on another thread: the household's name and what's waiting in words, or the problem in
/// words.
pub type JoinAnswer = Box<dyn FnOnce(Result<(String, Option<String>), String>) + Send>;

/// Work for a thread of its own (0.24.8: thousands deleted at once): it's handed the phone and a store of its own.
pub type Job = Box<dyn FnOnce(&dyn AppPhone, &talk_logic::kept::Kept) + Send>;
/// Plenty Connect's answer to a household message sent (TALK-03): its JSON, or the refusal's code and words.
pub type HouseholdAnswer = Result<serde_json::Value, (String, String)>;

/// A way to the phone from another thread (Plenty Core's `run_bulk`): runs what it's given there, with the phone and a
/// store of its own.
pub type Anywhere = Box<dyn FnOnce(&mut dyn FnMut(&dyn AppPhone, &Kept)) + Send>;

/// What reading a voice message gives back, on another thread: its waveform's bars and its length in milliseconds, or
/// nothing when it can't be read.
pub type VoiceRead = Box<dyn FnOnce(Option<(Vec<f32>, i64)>) + Send>;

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
    /// Reads the rows behind the three lists and hands them to `done`. On a phone this runs on a thread of its own,
    /// never the screen's (0.23.1, TF-01 to TF-03: 2,000 calls and 1,500 contacts read on the screen's thread froze it
    /// for seconds, long enough for Android's "isn't responding"). Here, at once. `before`: what the last load made,
    /// so only the contacts changed since are read again.
    fn read_lists_later(
        &self,
        want: Want,
        before: Option<Fresh>,
        done: Box<dyn FnOnce(ListRows) + Send>,
    ) {
        done(read_rows(
            &|q: &Query| self.query(q),
            &|max: i32| self.call_log(max),
            want,
            before.as_ref(),
        ));
    }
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
    /// The app steps back (to what was in front before it), as after a call it came to the front for.
    fn step_back(&self) {}
    /// Whether the phone or texting role was given or taken since this was last asked (Android tells an app
    /// nothing: Plenty Core's `telecom::roles_changed`).
    fn roles_changed(&self) -> bool {
        false
    }
    /// Asks for a role.
    fn ask_role(&self, role: Role);
    /// Opens Android's Default apps.
    fn open_default_apps(&self);
    /// Sends a text, keeping it in the outbox first.
    fn send_text(&self, to: &str, body: &str) -> bool;
    /// Opens a web address.
    fn open_link(&self, link: &str);
    /// Hands `uri` to another app (TALK-04, Plenty Core 0.35.0's `apps::hand_to`): the first of `prefer` (Plenty
    /// apps) that's on the phone, else whatever app Android offers for it.
    fn hand_to(&self, _prefer: &[&str], uri: &str) {
        self.open_link(uri);
    }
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
    /// Runs `job` on a thread of its own, with a store of its own, never the screen's (0.24.8, Declan: Talk closed
    /// deleting 2,500 contacts): `None` once it's taken. Here it's handed back, to be run at once.
    fn work_later(&self, job: Job) -> Option<Job> {
        Some(job)
    }
    /// The phone from a thread of its own (0.24.9, for `run_bulk`); `None` where there's none, to work here.
    fn anywhere(&self) -> Option<Anywhere> {
        None
    }
    /// Asks the carrier's voicemail app to fetch a voicemail's recording that isn't on the phone yet.
    fn fetch_voicemail(&self, _uri: &str) -> bool {
        false
    }
    /// A conversation opened: its texts from `address` marked read in Android's store, and its notification gone.
    fn conversation_read(&self, _address: &str) {}
    /// Mark as unread (a conversation row's hold menu): its newest text in becomes unread again in Android's store.
    fn conversation_unread(&self, _thread: i64) {}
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
    /// Several photos at once through Android's photo picker (at most `max`); none when the person backed out.
    fn pick_photos(&self, _max: usize, then: Box<dyn FnOnce(Vec<Vec<u8>>) + Send>) {
        self.pick_photo(Box::new(move |got| then(got.into_iter().collect())));
    }
    /// Android's share sheet with a file.
    fn share_file(&self, name: &str, mime: &str, bytes: &[u8]) -> bool;
    /// The phone's Android version (`SDK_INT`; 0 when it can't be read).
    fn sdk(&self) -> i32 {
        0
    }
    /// Sets the app's long-press shortcuts (C6, 0.25.6).
    fn set_shortcuts(&self, _all: &[plenty_shell::shortcut::Shortcut]) {}
    /// Makes a card link on Plenty Connect (K16, 0.25.6): `path` from `talk_logic::my_card::link_path`; `then` gets
    /// the link, or why not, on the screen's thread.
    /// With `photo`, the card's photo goes into the copy too.
    fn card_link(
        &self,
        _path: String,
        _photo: bool,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        then(Err(w("talk_card_link_failed")));
    }
    /// Whether Scan a business card's reading models are here (T18, 0.25.6).
    fn scan_ready(&self) -> bool {
        false
    }
    /// Downloads them, now or (`wifi_only`) once on Wi-Fi: `Ok(true)` when they're here, `Ok(false)` when it waits
    /// for Wi-Fi.
    fn fetch_scan_models(
        &self,
        _wifi_only: bool,
        then: Box<dyn FnOnce(Result<bool, String>) + Send>,
    ) {
        then(Err(talk_logic::w("talk_scan_download_failed")));
    }
    /// Takes a photo and reads it on this phone: the lines read, or the problem in words ("" when the photo was
    /// cancelled).
    fn read_card(&self, then: Box<dyn FnOnce(Result<String, String>) + Send>) {
        then(Err(String::new()));
    }
    /// Sets the birthday and anniversary reminders (X12, 0.25.6).
    fn plan_birthdays(&self, _plan: &[talk_logic::birthdays::Upcoming]) {}
    /// Sets the Call back later reminders (T9, 0.25.6) from what's kept.
    fn plan_call_backs(&self, _k: &Kept) {}
    /// Draws the placed Favourites widgets again (T29, 0.25.6).
    fn refresh_widgets(&self) {}
    /// Asks the home screen to place the Favourites widget: false when it can't be asked.
    fn pin_widget(&self) -> bool {
        false
    }
    /// Asks Android to add one of the app's Quick Settings tiles (`class`: "" for the first, `NewTextTile` for Talk's
    /// second, Plenty Core 0.35.3), named `label`; `then` gets whether it's there now, or
    /// `None` when Android can't ask (older Android, or another question was showing).
    fn request_tile(&self, _class: &str, _label: &str, then: Box<dyn FnOnce(Option<bool>) + Send>) {
        then(None);
    }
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
    /// The SIM's own emergency numbers, beside the ones known everywhere (TALK-08).
    fn emergency_numbers(&self) -> Vec<String> {
        Vec::new()
    }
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
    /// A photo from the phone's own camera app (the + in a conversation, DB-06); `None` when none was taken.
    fn take_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// A choice on one of those pages (Backups' how often and how many); false when it isn't one.
    fn shared_choice(&self, _key: &str, _value: &plenty_ui::settings::Value) -> bool {
        false
    }
    /// How Sync through a folder locks its files: `backup`, `own` or `none` (Plenty Core's `Lock`).
    fn sync_lock(&self) -> String {
        "backup".into()
    }
    /// Whether this phone has a backup password (Lock the sync files' With the backup password needs one).
    fn has_backup_password(&self) -> bool {
        false
    }
    /// Locks the sync files `lock` way (`own` with its `password`); `done` gets the words to show, on another
    /// thread.
    fn set_sync_lock(
        &self,
        _lock: &str,
        _password: Option<String>,
        done: Box<dyn FnOnce(String) + Send>,
    ) {
        done(String::new());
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
    /// A voice message's sound read (T11), off the screen's thread: its bars and length in ms (None: it couldn't be).
    fn voice_read(&self, _part: i64, then: VoiceRead) {
        then(None);
    }
    /// Plays a voice message from `from_ms`; `tick` hears where it is (ms; below 0 when it couldn't play) and whether
    /// it ended. False when it can't start.
    fn voice_play(&self, _part: i64, _from_ms: i64, _tick: Box<dyn Fn(i64, bool) + Send>) -> bool {
        false
    }
    /// Stops the voice message playing.
    fn voice_stop(&self) {}
    /// Starts recording a voice message (C-T1; the microphone is allowed). False when it wouldn't open.
    fn rec_start(&self) -> bool {
        false
    }
    /// Stops recording; when `keep`, `then` gets the voice message made (AMR-WB in 3GPP), else None.
    fn rec_stop(&self, _keep: bool, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// Opens a photo, video or file from a conversation (T2) in an app that shows it. False when none can.
    fn open_bytes(&self, _name: &str, _mime: &str, _bytes: &[u8]) -> bool {
        false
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
    /// sync runs; `then` gets the household's name and what came down but is waiting to go into the phone, in words
    /// (0.24.6: "2 contacts, 2 calls and 3 texts from Plenty Connect are waiting…"), or the problem in words, on
    /// another thread.
    fn join(&self, _link: plenty_sync::link::JoinLink, _name: Option<String>, then: JoinAnswer) {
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
    /// Flip to silence and pocket mode (T15, 0.25.7): the shell told what the phone's moves do while a call rings,
    /// from the settings (flip to silence waits out the emergency day).
    fn apply_ringing_moves(&self) {}
    /// Scans a code with the camera; `then` gets what it says.
    fn scan_code(&self, _prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Hide from screenshots: the app's screens show blank in screenshots and the recent apps while on.
    fn secure_screen(&self, _on: bool) {}
    /// Starts noticing screenshots on the open screen (Android 14 and newer; Plenty Core 0.34.7).
    fn watch_screenshots(&self) {}
    /// Whether someone tried a screenshot since this was last asked (then it's forgotten).
    fn screenshot_tried(&self) -> bool {
        false
    }
    /// Allow screenshot once (Plenty Core 0.34.8): takes the one screenshot and saves it with the phone's.
    fn screenshot_once(&self, _app: &str) {}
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
    /// Whether Android lets the call screen show over the lock screen as a full-screen notice (Android 14 and later
    /// ask; Plenty Core 0.34.5).
    fn full_screen_allowed(&self) -> bool {
        true
    }
    /// Android's page to let calls show over the lock screen.
    fn open_full_screen_page(&self) {}
    /// Fetches a picture message its notice is waiting for ("Tap to download"): its carrier address and
    /// transaction id. False when it couldn't start.
    fn fetch_mms(&self, _location: &str, _transaction: &str) -> bool {
        false
    }
    /// Sends again a text that didn't go (0.25.0, "Not sent · Tap to try again"): its row back in the outbox, and
    /// handed to Android again. False when it couldn't start.
    fn resend_text(&self, _id: i64, _to: &str, _body: &str) -> bool {
        false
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
    /// Where one of the family's needs stands on this phone (Plenty Core's permission flow).
    fn need_state(&self, _need: Need) -> NeedState {
        NeedState::NotOnThisPhone
    }
    /// Puts this app's colours and call notes in step with the other three's through the family store (TALK-05),
    /// away from the screen; `done` gets how many came here, on any thread.
    fn share_extras(&self, done: Box<dyn FnOnce(usize) + Send>) {
        done(0);
    }
    /// Everything a backup would hold, read from Android's stores away from the screen (Choose what to export).
    fn backup_parts(&self, then: Box<dyn FnOnce(Option<talk_logic::backups::Parts>) + Send>) {
        then(None);
    }
    /// A backup of what was chosen, to the share sheet; `done` gets the words to show.
    fn export_parts(
        &self,
        _parts: talk_logic::backups::Parts,
        done: Box<dyn FnOnce(String) + Send>,
    ) {
        done(String::new());
    }
    /// What was chosen of an opened backup, brought in; `done` gets the words to show.
    fn bring_in_parts(
        &self,
        _parts: talk_logic::backups::Parts,
        done: Box<dyn FnOnce(String) + Send>,
    ) {
        done(String::new());
    }
    /// Writes what Plenty Connect or a backup brought and that waited for a permission or role (0.24.6), away from
    /// the screen; `done` gets how many things went in, on any thread.
    fn write_waiting(&self, done: Box<dyn FnOnce(usize) + Send>) {
        done(0);
    }
    /// Android's own name for each number (its PhoneLookup, any form of the number), away from the screen; `done` gets
    /// each number with the name found, on any thread.
    fn lookup_names(&self, numbers: Vec<String>, done: NamesThen) {
        done(numbers.into_iter().map(|n| (n, None)).collect());
    }
    /// Asks for one need the family's way (Android's own question, or the closest switch, watched until it's back);
    /// `then` gets whether it's allowed, on any thread.
    fn fix_need(&self, _need: Need, then: Box<dyn FnOnce(bool) + Send>) {
        then(false);
    }
    /// A Permissions row's ask (Plenty Core 0.35.0, `permission::open_or_ask`): Android's question, or the closest
    /// switch, while it isn't allowed; Android's page for it once it is.
    fn open_or_ask_need(&self, need: Need, then: Box<dyn FnOnce(bool) + Send>) {
        self.fix_need(need, then);
    }
    /// Settles the sync clash shown (0.25.2, Plenty Core 0.35.0's `clash::settle`): 0 keeps this phone's version,
    /// 1 the other one, 2 both; Android's sync does it off the screen's thread and closes the clash once it's done.
    fn settle_clash(&self, _keep: i32) {}
    /// Lock the data on this phone (0.25.3): the data key ready before any store of Talk's is opened.
    fn data_key_ready(&self) {}
    /// Seals Talk's store when Lock the data on this phone is on, or opens it when it's off, off the screen's thread
    /// (turning it on sets the key first, so [`Kept`]s opened after read what's sealed).
    fn apply_data_lock(&self) {}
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
    /// Hands words to another app through Android's share sheet (X11's chips: To Do, Notes).
    fn share_words(&self, _title: &str, _words: &str) {}
    /// Offers an event to the phone's calendar apps through Android's "add an event" (X11's Add to calendar,
    /// 0.25.8): its title, start and end (ms since 1970; all day: midnight UTC to midnight UTC) and place.
    fn add_event(&self, _title: &str, _start: i64, _end: i64, _all_day: bool, _place: &str) {}
    /// TALK-03 (0.25.4): a ring, a question or an answer sent through Plenty Connect
    /// (`POST /api/v1/household-messages`); `then` gets the server's answer on another thread.
    fn household_send(
        &self,
        _body: serde_json::Value,
        then: Box<dyn FnOnce(HouseholdAnswer) + Send>,
    ) {
        then(Err((String::new(), String::new())));
    }
    /// TALK-03: this phone's choices sent to Plenty Connect when they changed, then the household and anything
    /// waiting fetched and taken in; `then` once done, on another thread.
    fn household_refresh(&self, then: Box<dyn FnOnce() + Send>) {
        then();
    }
    /// TALK-03: Plenty Connect's live channel held open while the app is in front, so a ring or a question comes at
    /// once (otherwise at the next sync or push).
    fn household_listen(&self) {}
    /// X13 (0.25.7): today's "I'm OK" check answered on Plenty Connect, with the phone's zone; `then` gets whether
    /// it was, on another thread.
    fn ok_check_answer(&self, then: Box<dyn FnOnce(bool) + Send>) {
        then(false);
    }
    /// TALK-03: whether I'm OK can be answered now: the app in front and the phone unlocked (the app isn't showing
    /// over the lock screen).
    fn unlocked_in_front(&self) -> bool {
        false
    }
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
    /// Send my settings (C14, 0.25.6).
    pub const SEND_SETTINGS: i32 = 15;
    /// Settings sent to you (C14, 0.25.6).
    pub const TAKE_SETTINGS: i32 = 16;
    /// The Favourites widget's page (N2, 0.25.6): Plenty Core's WidgetSettings with its live preview.
    pub const WIDGET_LOOK: i32 = 17;
}

/// Where a `plentyconnect://join` link opens the app (`run`'s `opened`): this, then the link.
pub const JOIN_PLACE: &str = "join_link:";

/// Screens' timing check (0.23.1): a debug build opened here ("seed:<contacts>:<calls>") is given made-up people and
/// calls, past first open, so the check times a phone with a full call log. A release build never takes it.
pub const SEED_PLACE: &str = "seed:";

/// The timing check's made-up people (Sam Testperson0…, 0400 7xx xxx) and calls (from them and from numbers nobody
/// has), on a debug build only.
fn seed(phone: &dyn AppPhone, u: &mut Ui, sizes: &str) {
    if !phone.package().ends_with(".debug") {
        return;
    }
    if sizes == SEED_LIVED {
        seed_lived(phone, u);
        return;
    }
    // deleted raw contacts for the timing check (0.25.2; the 6a had 7,665, Declan's 9a likely thousands): made-up
    // contacts in Plenty's account, then deleted as another app deletes them, so Android keeps each as deleted
    if let Some(n) = sizes.strip_prefix("gone:") {
        let n = n.trim().parse::<usize>().unwrap_or(0).min(5000);
        let groups = std::collections::BTreeMap::new();
        use plenty_shell::accounts;
        let account = (accounts::NAME, accounts::TYPE);
        let added = (0..n)
            .filter(|i| {
                let person = talk::records::Contact {
                    given: "Gone".into(),
                    family: format!("Testperson{i}"),
                    ..talk::records::Contact::default()
                };
                let ops = talk_logic::rows::insert_ops_in(&person, &groups, account);
                phone.batch(talk_logic::rows::CONTACTS_AUTHORITY, &ops)
            })
            .count();
        let raw = talk_logic::rows::RAW;
        // only the ones just made: the phone's own contacts in Plenty's account stay
        let made = "account_type = ? AND display_name LIKE 'Gone Testperson%'";
        let deleted = phone.delete_rows(raw, made, &[account.1]);
        phone.log(&format!("seed: gone {added} contacts, deleted {deleted}"));
        return;
    }
    // a full bin for Screens' select-all and Empty bin steps (0.25.0): made-up calls, nothing to bring back
    if let Some(n) = sizes.strip_prefix("bin:") {
        let n = n.trim().parse::<usize>().unwrap_or(0).min(5000);
        let now = phone.now();
        let put = (0..n)
            .filter(|i| {
                let title = format!("Made-up call {}", i + 1);
                let id = format!("seed{i}");
                let data = serde_json::json!({});
                talk_logic::bin::put(&u.k, "call", &id, &title, data, now).is_some()
            })
            .count();
        phone.log(&format!("seed: bin {put}"));
        return;
    }
    let mut parts = sizes
        .split(':')
        .map(|x| x.trim().parse::<usize>().unwrap_or(0));
    let contacts = parts.next().unwrap_or(0).min(5000);
    let calls = parts.next().unwrap_or(0).min(5000);
    let texts = parts.next().unwrap_or(0).min(2000);
    let groups = std::collections::BTreeMap::new();
    let mut added = 0;
    for i in 0..contacts {
        let person = talk::records::Contact {
            given: "Sam".into(),
            family: format!("Testperson{i}"),
            phones: vec![talk::records::Labelled {
                value: format!("04007{i:05}"),
                kind: 2,
                label: String::new(),
            }],
            ..talk::records::Contact::default()
        };
        let ops = talk_logic::rows::insert_ops(&person, &groups);
        if phone.batch(talk_logic::rows::CONTACTS_AUTHORITY, &ops) {
            added += 1;
        }
    }
    let now = phone.now();
    let ops: Vec<plenty_shell::rows::Op> = (0..calls)
        .map(|i| {
            let mut v = serde_json::Map::new();
            v.insert(
                "number".into(),
                serde_json::json!(format!("04007{:05}", (i * 7) % (contacts + 200))),
            );
            v.insert("type".into(), serde_json::json!((i % 3) + 1));
            v.insert(
                "date".into(),
                serde_json::json!(now - (i as i64) * 1_800_000),
            );
            v.insert("duration".into(), serde_json::json!(i % 300));
            v.insert("new".into(), serde_json::json!(0));
            plenty_shell::rows::Op {
                op: "insert".into(),
                uri: "content://call_log/calls".into(),
                values: v,
                ..plenty_shell::rows::Op::default()
            }
        })
        .collect();
    let logged = ops.chunks(500).all(|part| phone.batch("call_log", part));
    u.k.opened = true;
    // texts (the names check, Talk being the texting app): from the made-up people, each in the +61 form their
    // contact doesn't use, and from numbers nobody has
    let text_ops: Vec<plenty_shell::rows::Op> = (0..texts)
        .map(|i| {
            let mut v = serde_json::Map::new();
            let person = (i * 3) % contacts.max(1);
            let who = if i % 4 == 3 {
                format!("+614009{i:05}")
            } else {
                format!("+614007{person:05}")
            };
            v.insert("address".into(), serde_json::json!(who));
            v.insert(
                "body".into(),
                serde_json::json!(format!("Made-up text {i}")),
            );
            v.insert("date".into(), serde_json::json!(now - (i as i64) * 600_000));
            v.insert("read".into(), serde_json::json!(1));
            v.insert("type".into(), serde_json::json!(1));
            plenty_shell::rows::Op {
                op: "insert".into(),
                uri: "content://sms/inbox".into(),
                values: v,
                ..plenty_shell::rows::Op::default()
            }
        })
        .collect();
    let texted = text_ops.chunks(200).all(|part| phone.batch("sms", part));
    u.k.asked_default = true;
    save(phone, u);
    phone.log(&format!(
        "seed: {added} contacts, {} calls, {} texts",
        if logged { calls } else { 0 },
        if texted { texts } else { 0 }
    ));
}

/// Screens' lived-in pictures (0.25.0, for the website and F-Droid): a debug build opened at "seed:lived" is given
/// eight made-up people with names, their calls and their texts, past first open, so the pictures show a phone in
/// use. Public pictures show names, never phone numbers (Declan, 26 Dec 2026), so every call and text is with someone
/// saved; the numbers are ACMA's made-up mobile numbers (0491 570 xxx), shown only where a screen must show one.
pub const SEED_LIVED: &str = "lived";

/// The lived-in pictures' people: given name, family name, their number, pinned.
const LIVED_PEOPLE: [(&str, &str, &str, bool); 8] = [
    ("Mia", "Thompson", "0491570110", true),
    ("Oliver", "Nguyen", "0491570156", true),
    ("Charlotte", "Wilson", "0491570157", false),
    ("Jack", "Patel", "0491570158", false),
    ("Amelia", "Brown", "0491570159", false),
    ("Noah", "Kelly", "0491570006", false),
    ("Grace", "Walker", "0491570313", true),
    ("Henry", "Chen", "0491570737", false),
];

/// The lived-in pictures' texts, newest first: whose (a place in [`LIVED_PEOPLE`]), sent by this phone, the words,
/// and how many minutes ago.
const LIVED_TEXTS: [(usize, bool, &str, i64); 16] = [
    (0, false, "Perfect, see you then!", 4),
    (0, true, "Yes! 12:30 at the usual place?", 6),
    (0, false, "Are we still on for lunch on Saturday?", 9),
    (1, false, "Running 10 minutes late, sorry", 38),
    (1, true, "No worries, I'll grab us a table", 41),
    (6, true, "On my way home now", 95),
    (6, false, "Dinner's ready in 20 minutes", 102),
    (2, false, "Can you send me the weekend photos?", 180),
    (3, false, "Thanks so much, it was a great day", 320),
    (3, true, "Happy birthday! Have a lovely day", 330),
    (4, false, "The plumber is coming on Tuesday", 610),
    (5, false, "Training has moved to 5 pm this week", 1440),
    (7, false, "Did you get the tickets?", 1500),
    (7, true, "Got them, row F", 1510),
    (5, false, "Thanks for the recipe!", 2900),
    (2, false, "See you at the markets on Sunday", 4300),
];

/// The lived-in pictures' calls, newest first: whose, the kind (Android's: 1 incoming, 2 outgoing, 3 missed), how
/// long in seconds, and how many minutes ago.
const LIVED_CALLS: [(usize, i64, i64, i64); 14] = [
    (6, 1, 312, 25),
    (1, 3, 0, 52),
    (0, 2, 145, 130),
    (3, 1, 780, 260),
    (4, 2, 64, 400),
    (2, 3, 0, 700),
    (4, 1, 1220, 1380),
    (0, 1, 95, 1460),
    (5, 2, 33, 1900),
    (7, 1, 410, 2600),
    (3, 2, 205, 3100),
    (5, 3, 0, 3900),
    (2, 1, 56, 4500),
    (1, 2, 600, 5800),
];

/// [`seed`] at "seed:lived": the lived-in pictures' people, calls and texts, written into Android's own lists.
fn seed_lived(phone: &dyn AppPhone, u: &mut Ui) {
    let groups = std::collections::BTreeMap::new();
    let mut added = 0;
    for (given, family, number, pinned) in LIVED_PEOPLE {
        let person = talk::records::Contact {
            given: given.into(),
            family: family.into(),
            phones: vec![talk::records::Labelled {
                value: number.into(),
                kind: 2,
                label: String::new(),
            }],
            emails: vec![talk::records::Labelled {
                value: format!("{}@example.org", given.to_lowercase()),
                kind: 1,
                label: String::new(),
            }],
            starred: pinned,
            ..talk::records::Contact::default()
        };
        let ops = talk_logic::rows::insert_ops(&person, &groups);
        if phone.batch(talk_logic::rows::CONTACTS_AUTHORITY, &ops) {
            added += 1;
        }
    }
    let now = phone.now();
    let number_of = |who: usize| LIVED_PEOPLE.get(who).map(|p| p.2).unwrap_or_default();
    let calls: Vec<plenty_shell::rows::Op> = LIVED_CALLS
        .iter()
        .map(|(who, kind, secs, ago)| {
            let mut v = serde_json::Map::new();
            v.insert("number".into(), serde_json::json!(number_of(*who)));
            v.insert("type".into(), serde_json::json!(kind));
            v.insert("date".into(), serde_json::json!(now - ago * 60_000));
            v.insert("duration".into(), serde_json::json!(secs));
            v.insert("new".into(), serde_json::json!(0));
            plenty_shell::rows::Op {
                op: "insert".into(),
                uri: "content://call_log/calls".into(),
                values: v,
                ..plenty_shell::rows::Op::default()
            }
        })
        .collect();
    let logged = phone.batch("call_log", &calls);
    let texts: Vec<plenty_shell::rows::Op> = LIVED_TEXTS
        .iter()
        .map(|(who, mine, words, ago)| {
            let mut v = serde_json::Map::new();
            v.insert("address".into(), serde_json::json!(number_of(*who)));
            v.insert("body".into(), serde_json::json!(words));
            v.insert("date".into(), serde_json::json!(now - ago * 60_000));
            v.insert("read".into(), serde_json::json!(1));
            v.insert("type".into(), serde_json::json!(if *mine { 2 } else { 1 }));
            plenty_shell::rows::Op {
                op: "insert".into(),
                uri: if *mine {
                    "content://sms/sent".into()
                } else {
                    "content://sms/inbox".into()
                },
                values: v,
                ..plenty_shell::rows::Op::default()
            }
        })
        .collect();
    let texted = phone.batch("sms", &texts);
    u.k.opened = true;
    u.k.asked_default = true;
    save(phone, u);
    phone.log(&format!(
        "seed: lived {added} contacts, {} calls, {} texts",
        if logged { LIVED_CALLS.len() } else { 0 },
        if texted { LIVED_TEXTS.len() } else { 0 }
    ));
}

/// A debug build opened here: the kept copy's contacts are left out and the first load's contacts read fails, so
/// the contacts come after the messages (the names check's hard case; Android's lookup must name them meanwhile).
pub const CONTACTS_LATE_PLACE: &str = "test:contacts_late";

thread_local! {
    /// The scheduled texts the open conversation shows, in order (their bubbles' keys are places in this).
    static SCHEDULED_SHOWN: std::cell::RefCell<Vec<i64>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The contacts sent in the open conversation's picture messages, by bubble key (0.25.8).
    pub(crate) static CARDS_SHOWN: std::cell::RefCell<std::collections::HashMap<i32, Vec<u8>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    /// The suggestion chips under the newest text that came in, and what each does (X11, 0.25.8).
    static CHIPS: std::cell::RefCell<Vec<talk_logic::suggest::Offer>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The text React is for (T30).
    pub(crate) static REACT_TEXT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

static CONTACTS_LATE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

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
    /// The app came to the front for a call (its notice or full-screen): once it ends, the app steps back.
    call_opened_app: bool,
    before_sub: i32,
    /// The pages Back goes back through (0.24.7, [`nav`]).
    trail: plenty_ui::pages::Stack<nav::Step>,
    /// Back is opening a page from the trail: it isn't added again.
    going_back: bool,
    settings_stack: Vec<String>,
    settings_rows: Vec<Vec<plenty_ui::settings::Row>>,
    tabs: Vec<TalkTab>,
    ringing_shown: Option<String>,
    /// The open conversation's picture messages not fetched yet, by their bubble's key: (carrier address,
    /// transaction id), for "Tap to download".
    mms_waiting: std::collections::HashMap<i32, (String, String)>,
    /// The picture messages being downloaded after a tap (their bubble's key), shown as "Downloading…".
    mms_downloading: std::collections::HashSet<i32>,
    /// The open conversation's newest message (its bubble's key), so the list goes to its end when it changes.
    conv_newest: Option<i32>,
    /// What the Messages tab's search and chip find in the texts themselves (T1, 0.25.1).
    finds: std::cell::RefCell<Finds>,
    /// The Dates chip's days (milliseconds, the end not included).
    dates: Option<(i64, i64)>,
    /// The call whose SIM was asked for (a call in `choose_sim`), so it's asked once.
    sim_asked: Option<String>,
    over_lock: bool,
    /// App lock was up when the call screen came (Plenty Core 0.34.9 draws it over everything): it stepped aside
    /// for the call and comes back as the call screen closes.
    lock_under_call: bool,
    more: more::More,
    /// The join link on the join screen.
    join_link: Option<plenty_sync::link::JoinLink>,
    /// The call screen's buttons, in order (`answers::CallButton`'s ids), and the call shown.
    call_keys: Vec<&'static str>,
    call_main: String,
    phone: Rc<dyn AppPhone>,
    /// Each number's contact (the last nine digits to a place in `contacts`), made once when the contacts are read:
    /// a call list no longer looks through every contact for every row (TF-02).
    by_number: std::collections::HashMap<String, usize>,
    /// Numbers Android's PhoneLookup named when the contacts read didn't (the last nine digits to the name), kept
    /// until a later lookup says otherwise; `asked`: those asked since the last good read.
    looked_up: RefCell<std::collections::HashMap<String, String>>,
    asked: RefCell<std::collections::HashSet<String>>,
    /// What each tab last drew (its search and chip) and how many rows, so going back to a tab keeps it (TF-03).
    /// Cleared whenever the lists change.
    built: RefCell<[Option<(String, usize)>; 3]>,
    /// The lists' loading off the screen's thread.
    loads: Loads,
    /// The start's first frame shows each list's first page only; the rest follows that frame (TF-02).
    first_page: std::cell::Cell<bool>,
    /// The rows chosen on a tab (0.24.6: hold one, tap more; Plenty Core's `Selection`), and which tab.
    sel: plenty_ui::select::Selection,
    sel_tab: i32,
}

/// The lists' loading off the screen's thread (0.23.1).
#[derive(Default)]
struct Loads {
    /// A load is on its way.
    busy: bool,
    /// The next load is the start's or coming back's: when it finds nothing changed, nothing is drawn again.
    quiet: bool,
    /// Another was asked for meanwhile: one more follows.
    again: bool,
    /// When the last one was asked for (ms), and the permissions it had (contacts, calls, texts).
    at: i64,
    perms: (bool, bool, bool),
    /// The lists have been filled at least once (from the kept copy or a load).
    seen: bool,
}

/// Which lists a load reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Want {
    /// Contacts (and their groups).
    pub contacts: bool,
    /// The call log.
    pub calls: bool,
    /// The conversations.
    pub texts: bool,
}

/// Android's rows behind the three lists, as read (and as kept for the next start's first frame).
#[derive(Debug, Clone, Default)]
pub struct ListRows {
    /// What was asked for.
    pub want: Want,
    /// Contacts' groups.
    pub groups: Vec<Row>,
    /// Contacts' data rows.
    pub contacts: Vec<Row>,
    /// The call log (JSON).
    pub calls: String,
    /// The texts' addresses.
    pub canonical: Vec<Row>,
    /// The conversations.
    pub convs: Vec<Row>,
    /// The texts not read yet (their conversation only): the unread counts.
    pub unread: Vec<Row>,
    /// Each contact's id and when it last changed (empty when Android didn't say).
    pub stamps: std::collections::BTreeMap<String, i64>,
    /// The contacts kept from the last load, unchanged since; `contacts` then holds only the changed ones' rows.
    pub unchanged: Option<Vec<PhoneContact>>,
    /// How many times Android's contacts couldn't be read in this load (each tried again a moment later).
    pub failed: usize,
}

/// How long the screen took (0.23.1, TF-02 and TF-03): something marked (the start, a tab chosen) is logged once the
/// next frame is drawn, as "time: <what> <ms> ms". Screens' timing check reads these lines.
mod timing {
    use std::cell::RefCell;
    use std::time::Instant;

    thread_local! {
        static WAITING: RefCell<Option<(&'static str, Instant)>> = const { RefCell::new(None) };
        static WHOLE_LIST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        static LOAD_AFTER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        static OTHERS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// Coming back: the lists are read again once the frame back is drawn, so the read doesn't slow that frame.
    pub(crate) fn load_after_frame() {
        LOAD_AFTER.with(|w| w.set(true));
    }

    /// The tabs not in front are built once the frame is drawn ([`crate::build_others`]).
    pub(crate) fn others_after_frame() {
        OTHERS.with(|w| w.set(true));
    }

    /// Whether the other tabs wait for the frame just drawn (taken).
    pub(crate) fn take_others() -> bool {
        OTHERS.with(|w| w.replace(false))
    }

    /// Whether a load waits for the frame just drawn (taken).
    pub(crate) fn take_load_after() -> bool {
        LOAD_AFTER.with(|w| w.replace(false))
    }

    /// The first frame showed only the list's first page: the rest is drawn once that frame is up.
    pub(crate) fn whole_list_after_frame() {
        WHOLE_LIST.with(|w| w.set(true));
    }

    /// Whether the rest of the list waits for the frame just drawn (taken).
    pub(crate) fn take_whole_list() -> bool {
        WHOLE_LIST.with(|w| w.replace(false))
    }

    /// Something to time from now to the next frame (a start not drawn yet keeps its own mark).
    pub(crate) fn mark(what: &'static str) {
        WAITING.with(|w| {
            if let Ok(mut w) = w.try_borrow_mut() {
                if !matches!(*w, Some(("first frame", _))) {
                    *w = Some((what, Instant::now()));
                }
            }
        });
    }

    thread_local! {
        static STARTED: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
    }

    /// How long since the app started on its window (ms).
    pub(crate) fn since_start() -> u128 {
        STARTED.with(|s| s.get().map_or(0, |at| at.elapsed().as_millis()))
    }

    /// The app starting on a window: timed to its first frame.
    pub(crate) fn start() {
        STARTED.with(|s| s.set(Some(Instant::now())));
        WAITING.with(|w| {
            if let Ok(mut w) = w.try_borrow_mut() {
                *w = Some(("first frame", Instant::now()));
            }
        });
    }

    /// What was marked and how long ago (ms), taken (a frame was just drawn).
    pub(crate) fn drawn() -> Option<(&'static str, u128)> {
        WAITING.with(|w| {
            w.try_borrow_mut()
                .ok()
                .and_then(|mut w| w.take())
                .map(|(what, at)| (what, at.elapsed().as_millis()))
        })
    }
}

/// The rows the start's first frame builds (a few screenfuls: a fling straight away still finds rows); the rest
/// follow once it's drawn, with the other tabs' first screens, then all of theirs a frame later.
const FIRST_PAGE: usize = 60;

/// How many of the newest calls the Calls tab shows.
const CALLS_SHOWN: i32 = 2000;

/// Reads the rows behind the lists (on whichever thread calls it).
pub fn read_rows(
    query: &dyn Fn(&Query) -> Option<Vec<Row>>,
    call_log: &dyn Fn(i32) -> String,
    want: Want,
    before: Option<&Fresh>,
) -> ListRows {
    let mut r = ListRows {
        want,
        ..ListRows::default()
    };
    // the names check's hard case (a debug build, once): this load's contacts read fails
    let late = CONTACTS_LATE.swap(false, std::sync::atomic::Ordering::SeqCst);
    let query = |q: &Query| {
        if late && q.uri == talk_logic::rows::DATA {
            None
        } else {
            query(q)
        }
    };
    if want.contacts {
        r.groups = query(&talk_logic::rows::groups_query()).unwrap_or_default();
        let stamps = query(&talk_logic::rows::contact_stamps_query())
            .map(|rows| talk_logic::rows::stamps_from_rows(&rows))
            .unwrap_or_default();
        // a read that failed (Android's store threw) is no read: it never empties the list (Declan, 24 Dec: names
        // missing in Messages for a long time)
        let mut failed = 0;
        let mut tried = |q: &Query| {
            for wait in CONTACTS_RETRY_MS {
                if let Some(rows) = query(q) {
                    return Some(rows);
                }
                failed += 1;
                std::thread::sleep(std::time::Duration::from_millis(wait));
            }
            let rows = query(q);
            failed += usize::from(rows.is_none());
            rows
        };
        let read = match before.and_then(|b| changed_since(b, &r.groups, &stamps)) {
            Some((same, ids)) if ids.is_empty() => Some((Vec::new(), Some(same))),
            Some((same, ids)) => {
                tried(&talk_logic::rows::contacts_query_for(&ids)).map(|rows| (rows, Some(same)))
            }
            None => tried(&talk_logic::rows::contacts_query()).map(|rows| (rows, None)),
        };
        r.failed = failed;
        match read {
            Some((rows, unchanged)) => {
                // a stamp only for a contact this read has (or kept): one it missed is read again next time
                let mut have = talk_logic::rows::contact_ids(&rows);
                have.extend(unchanged.iter().flatten().map(|c| c.contact.id.clone()));
                r.stamps = stamps
                    .into_iter()
                    .filter(|(id, _)| have.contains(id))
                    .collect();
                r.contacts = rows;
                r.unchanged = unchanged;
            }
            None => match before.filter(|b| b.contacts.is_some()) {
                // the last load's contacts stay, as they were
                Some(b) => {
                    r.groups = b.groups.clone();
                    r.stamps = b.stamps.clone();
                    r.unchanged = b.contacts.clone();
                }
                None => r.want.contacts = false,
            },
        }
    }
    if want.calls {
        r.calls = call_log(CALLS_SHOWN);
    }
    if want.texts {
        r.canonical = query(&talk_logic::rows::canonical_query()).unwrap_or_default();
        r.convs = query(&talk_logic::rows::conversations_query()).unwrap_or_default();
        r.unread = query(&talk_logic::rows::unread_query()).unwrap_or_default();
    }
    r
}

/// A read of Android's contacts that failed is tried again after these waits (ms), then the last list stays.
const CONTACTS_RETRY_MS: [u64; 2] = [150, 500];

/// More contacts changed than this since the last load: all are read again (one query, not a long list of ids).
const READ_ONE_BY_ONE: usize = 300;

/// The contacts a load keeps from the last one (`before`), and the ids of those to read again; `None`: read them all
/// (nothing to start from, Android didn't say when each changed, the groups changed, or too many changed).
fn changed_since(
    before: &Fresh,
    groups: &[Row],
    now: &std::collections::BTreeMap<String, i64>,
) -> Option<(Vec<PhoneContact>, Vec<String>)> {
    let kept = before.contacts.as_ref()?;
    if now.is_empty() || before.stamps.is_empty() || before.groups != groups {
        return None;
    }
    let ids: std::collections::BTreeSet<&String> = now
        .iter()
        .filter(|(id, at)| before.stamps.get(*id) != Some(*at))
        .map(|(id, _)| id)
        .collect();
    if ids.len() > READ_ONE_BY_ONE {
        return None;
    }
    let same = kept
        .iter()
        .filter(|c| now.contains_key(&c.contact.id) && !ids.contains(&c.contact.id))
        .cloned()
        .collect();
    Some((same, ids.into_iter().cloned().collect()))
}

/// The lists made from the rows (on the loading thread too): `None` for one that wasn't read. Kept whole for the next
/// start (0.24.2: typed, so reading it back takes milliseconds; Android's raw rows took 2 s with 5,237 contacts).
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Fresh {
    contacts: Option<Vec<PhoneContact>>,
    lines: Option<Vec<talk::calls::Group>>,
    convs: Option<Vec<Conversation>>,
    /// The groups' rows and each contact's last change, as read with `contacts`: the next load reads only what changed.
    groups: Vec<Row>,
    stamps: std::collections::BTreeMap<String, i64>,
}

/// Makes the lists from their rows. `offset`: the time zone's (ms); `group`: "Group calls in a row".
pub fn fresh_from(rows: &ListRows, offset: i64, group: bool) -> Fresh {
    Fresh {
        contacts: rows.want.contacts.then(|| {
            let groups = talk_logic::rows::groups_from_rows(&rows.groups);
            let mut list = rows.unchanged.clone().unwrap_or_default();
            list.extend(talk_logic::rows::contacts_from_rows(
                &rows.contacts,
                &groups,
            ));
            list
        }),
        lines: rows.want.calls.then(|| {
            let calls = talk_logic::rows::calls_from_log(&rows.calls, |ms| civil(ms + offset).0);
            talk::calls::group(&calls, group)
        }),
        convs: rows.want.texts.then(|| {
            let mut c = talk_logic::rows::conversations_from_rows(&rows.convs, &rows.canonical);
            talk_logic::rows::count_unread(&mut c, &rows.unread);
            c
        }),
        groups: rows.groups.clone(),
        stamps: rows.stamps.clone(),
    }
}

/// The lists as the last load made them, while the app's process lives: coming back after Back draws from these
/// at once, without reading the kept copy again.
static LAST_LISTS: std::sync::Mutex<Option<Fresh>> = std::sync::Mutex::new(None);

/// 0.24.1's copy of Android's raw rows (taken away once the typed copy is written).
const LISTS_CACHE: &str = "lists-cache.json";

/// The lists kept for the next start's first frame (the app's own private folder): [`Fresh`] whole, typed.
const LISTS_KEPT: &str = "lists-kept.json";

#[derive(serde::Serialize, serde::Deserialize)]
struct KeptLists {
    v: u32,
    lists: Fresh,
}

/// Keeps the lists for the next start (written whole, then moved into place, so a half-written copy is never read).
pub fn keep_lists(dir: &std::path::Path, lists: &Fresh) {
    let kept = KeptLists {
        v: 2,
        lists: lists.clone(),
    };
    let Ok(text) = serde_json::to_vec(&kept) else {
        return;
    };
    let part = dir.join(format!("{LISTS_KEPT}.part"));
    if std::fs::write(&part, text).is_ok() {
        let _ = std::fs::rename(&part, dir.join(LISTS_KEPT));
        let _ = std::fs::remove_file(dir.join(LISTS_CACHE));
    }
}

/// The lists kept by the last load, for what the app may still read (a permission taken away since leaves its part
/// out).
pub fn kept_lists(dir: &std::path::Path, allowed: Want) -> Option<Fresh> {
    let text = std::fs::read(dir.join(LISTS_KEPT)).ok()?;
    let kept: KeptLists = serde_json::from_slice(&text).ok()?;
    (kept.v == 2).then(|| allowed_only(kept.lists, allowed))
}

/// 0.24.1's copy of Android's raw rows, for the first start after the update only (it's then kept typed and this
/// one taken away): with Declan's 5,237 contacts the first load takes about 5 s, so without it that start would show
/// empty lists until then.
pub fn old_kept_rows(dir: &std::path::Path, allowed: Want) -> Option<ListRows> {
    let text = std::fs::read(dir.join(LISTS_CACHE)).ok()?;
    let mut v: serde_json::Value = serde_json::from_slice(&text).ok()?;
    if v.get("v").and_then(|x| x.as_i64()) != Some(1) {
        return None;
    }
    let had = |k: &str| v.get(k).and_then(|x| x.as_bool()).unwrap_or(false);
    let want = Want {
        contacts: had("contacts") && allowed.contacts,
        calls: had("calls") && allowed.calls,
        texts: had("texts") && allowed.texts,
    };
    let mut rows = |key: &str, read: bool| -> Vec<Row> {
        match v.get_mut(key).map(serde_json::Value::take) {
            Some(serde_json::Value::Array(a)) if read => a
                .into_iter()
                .filter_map(|x| match x {
                    serde_json::Value::Object(r) => Some(r),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        }
    };
    let groups = rows("group_rows", want.contacts);
    let contacts = rows("contact_rows", want.contacts);
    let canonical = rows("canonical_rows", want.texts);
    let convs = rows("conversation_rows", want.texts);
    let unread = rows("unread_rows", want.texts);
    let calls = match v.get("call_log").and_then(|x| x.as_str()) {
        Some(log) if want.calls => log.to_string(),
        _ => String::new(),
    };
    Some(ListRows {
        want,
        groups,
        contacts,
        calls,
        canonical,
        convs,
        unread,
        ..ListRows::default()
    })
}

/// The lists without what may no longer be read.
fn allowed_only(mut f: Fresh, allowed: Want) -> Fresh {
    if !allowed.contacts {
        f.contacts = None;
        f.stamps.clear();
    }
    if !allowed.calls {
        f.lines = None;
    }
    if !allowed.texts {
        f.convs = None;
    }
    f
}

/// Takes the kept copy away (a permission was taken away, or the app was reset).
pub fn forget_rows(dir: &std::path::Path) {
    let _ = std::fs::remove_file(dir.join(LISTS_CACHE));
    let _ = std::fs::remove_file(dir.join(LISTS_KEPT));
}

/// Words for the screen with the last two kept together, never one word alone on the last line (Plenty Core 0.34.8).
fn together(text: &str) -> SharedString {
    plenty_ui::words::no_lone_word(text).into()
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
    /// The first contact (in the list's order) with this number, as `numbers::same` matches them.
    fn contact_for(&self, number: &str) -> Option<&PhoneContact> {
        let d = talk::numbers::digits(number);
        if d.is_empty() {
            return None;
        }
        self.by_number.get(&d).and_then(|i| self.contacts.get(*i))
    }

    fn name_for(&self, number: &str) -> Option<String> {
        self.contact_for(number)
            .map(|c| c.contact.display(self.k.on("start_name_with_surname")))
            .or_else(|| self.looked_up_name(number))
    }

    /// Android's own name for a number no contact here has (see [`ask_names`]).
    fn looked_up_name(&self, number: &str) -> Option<String> {
        let d = talk::numbers::digits(number);
        self.looked_up.try_borrow().ok()?.get(&d).cloned()
    }

    /// The contacts changed: what each number leads to is made again, and every tab draws afresh.
    fn index_numbers(&mut self) {
        self.by_number = number_index(&self.contacts);
        self.forget_built();
    }

    /// Every tab draws afresh next time (its lists changed).
    fn forget_built(&self) {
        if let Ok(mut b) = self.built.try_borrow_mut() {
            *b = Default::default();
        }
    }

    fn colour_of(&self, c: &PhoneContact) -> u32 {
        talk::colour::of(
            self.colours.get(&c.lookup).map(String::as_str),
            &c.contact.display(false),
        )
    }
}

impl Ui {
    /// The app's state at start: nothing read yet.
    fn new(f: Flavour, k: Kept, tabs: Vec<TalkTab>, phone: Rc<dyn AppPhone>) -> Ui {
        Ui {
            sel: plenty_ui::select::Selection::default(),
            sel_tab: -1,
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
            call_opened_app: false,
            before_sub: screen::TABS,
            trail: plenty_ui::pages::Stack::default(),
            going_back: false,
            settings_stack: Vec::new(),
            settings_rows: Vec::new(),
            tabs,
            ringing_shown: None,
            sim_asked: None,
            mms_waiting: std::collections::HashMap::new(),
            mms_downloading: std::collections::HashSet::new(),
            conv_newest: None,
            finds: std::cell::RefCell::new(Finds::default()),
            dates: None,
            over_lock: false,
            lock_under_call: false,
            more: more::More::default(),
            join_link: None,
            call_keys: Vec::new(),
            call_main: String::new(),
            phone,
            by_number: std::collections::HashMap::new(),
            looked_up: RefCell::default(),
            asked: RefCell::default(),
            built: RefCell::new(Default::default()),
            loads: Loads::default(),
            first_page: std::cell::Cell::new(true),
        }
    }
}

type Shared = Rc<RefCell<Ui>>;

/// Each number's first contact (the last nine digits to a place in the list), as `Ui::name_for` used to find it by
/// looking through the list.
fn number_index(contacts: &[PhoneContact]) -> std::collections::HashMap<String, usize> {
    let mut by: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (i, c) in contacts.iter().enumerate() {
        for p in &c.contact.phones {
            let d = talk::numbers::digits(&p.value);
            if !d.is_empty() {
                by.entry(d).or_insert(i);
            }
        }
    }
    by
}

/// The contacts read now (an edit, a merge: what follows needs them at once). The lists' own loads run off the
/// screen's thread ([`load_later`]).
fn load_contacts(phone: &dyn AppPhone, u: &mut Ui) {
    let groups = phone
        .query(&talk_logic::rows::groups_query())
        .map(|r| talk_logic::rows::groups_from_rows(&r))
        .unwrap_or_default();
    let list = phone
        .query(&talk_logic::rows::contacts_query())
        .map(|r| talk_logic::rows::contacts_from_rows(&r, &groups))
        .unwrap_or_default();
    keep_contacts(u, list);
    // the long-press shortcuts follow the favourites (C6, 0.25.6)
    reach::set_shortcuts(phone, u);
    // and the birthday reminders the contacts (X12)
    birthdays::replan(phone, u);
    // and the Tidy up banner's count (T16)
    people::count_doubled(u);
}

/// The contacts as read, with the private ones (only in Plenty apps, the household's "Family" among them, as
/// 0.20.4), in the list's order, each number's contact found once.
fn keep_contacts(u: &mut Ui, mut list: Vec<PhoneContact>) {
    // once the contacts live in Plenty's store (0.25.1): Plenty's own, never the originals or the copies for others
    talk_logic::store_move::shown(&u.k, &mut list);
    // 0.25.8: the copies of Talk's contacts kept in the phone's list for other apps are never shown twice
    list.retain(|c| !talk_logic::storage::is_mirror(&u.k, &c.lookup));
    // Talk's own contacts (Plenty Connect's live here from 0.25.8) are always shown
    if let Some(st) = &u.k.store {
        list.extend(talk_logic::shared::phone_contacts(st));
    }
    let surname = u.k.on("start_name_with_surname");
    list.sort_by_cached_key(|c| c.contact.display(surname).to_lowercase());
    u.contacts = list;
    u.colours = u.k.colours();
    u.index_numbers();
}

fn load_calls(phone: &dyn AppPhone, u: &mut Ui) {
    let now = phone.now();
    let offset = phone.offset(now);
    let rows =
        talk_logic::rows::calls_from_log(&phone.call_log(CALLS_SHOWN), |ms| civil(ms + offset).0);
    u.lines = talk::calls::group(&rows, u.k.on("group_subsequent_calls"));
    u.forget_built();
}

fn load_conversations(phone: &dyn AppPhone, u: &mut Ui) {
    let canonical = phone
        .query(&talk_logic::rows::canonical_query())
        .unwrap_or_default();
    u.convs = phone
        .query(&talk_logic::rows::conversations_query())
        .map(|r| talk_logic::rows::conversations_from_rows(&r, &canonical))
        .unwrap_or_default();
    u.finds.borrow_mut().key.clear();
    u.forget_built();
}

/// The permissions the lists need: contacts, the call log, texts.
fn list_perms(phone: &dyn AppPhone) -> (bool, bool, bool) {
    (
        phone.has_permission(READ_CONTACTS),
        phone.has_permission("android.permission.READ_CALL_LOG"),
        phone.has_permission("android.permission.READ_SMS"),
    )
}

/// The lists this app shows, and which of them it may read now.
fn want(phone: &dyn AppPhone, u: &Ui) -> (Want, Want) {
    let shown = Want {
        contacts: true,
        calls: u.f.calls(),
        texts: u.f.texting(),
    };
    let (c, l, t) = list_perms(phone);
    (
        shown,
        Want {
            contacts: shown.contacts && c,
            calls: shown.calls && l,
            texts: shown.texts && t,
        },
    )
}

/// The lists as the last load left them (the start's first frame: drawn at once, before Android is asked).
fn lists_from_cache(phone: &dyn AppPhone, u: &mut Ui) {
    let Some(dir) = phone.files() else {
        return;
    };
    let (_, mut allowed) = want(phone, u);
    if !allowed.contacts && !allowed.calls && !allowed.texts {
        forget_rows(&dir);
        return;
    }
    if CONTACTS_LATE.load(std::sync::atomic::Ordering::SeqCst) {
        allowed.contacts = false;
    }
    let clock = std::time::Instant::now();
    // still in this process (coming back after Back): the lists as they were; else the copy the last load kept
    let last = LAST_LISTS.lock().ok().and_then(|l| l.clone());
    let fresh = last
        .map(|f| allowed_only(f, allowed))
        .or_else(|| kept_lists(&dir, allowed))
        .or_else(|| {
            // the first start after 0.24.1: its copy of the raw rows, kept typed from now on
            let rows = old_kept_rows(&dir, allowed)?;
            let offset = phone.offset(phone.now());
            let fresh = fresh_from(&rows, offset, u.k.on("group_subsequent_calls"));
            keep_lists(&dir, &fresh);
            Some(fresh)
        });
    if let Some(fresh) = fresh {
        if let Ok(mut l) = LAST_LISTS.lock() {
            *l = Some(fresh.clone());
        }
        take_lists(u, fresh);
        phone.log(&format!(
            "time: lists from the kept copy {} ms",
            clock.elapsed().as_millis()
        ));
    }
}

/// The lists read again off the screen's thread; the tabs redraw when they arrive. One load at a time: asked for
/// while one is on its way, one more follows it.
fn load_later(phone: &dyn AppPhone, u: &mut Ui) {
    let quiet = std::mem::take(&mut u.loads.quiet);
    if u.loads.busy {
        u.loads.again = true;
        return;
    }
    let (wanted, _) = want(phone, u);
    let started = phone.now();
    u.loads.busy = true;
    u.loads.at = started;
    u.loads.perms = list_perms(phone);
    let offset = phone.offset(started);
    let group = u.k.on("group_subsequent_calls");
    let dir = phone.files();
    let clock = std::time::Instant::now();
    let before = LAST_LISTS.lock().ok().and_then(|l| l.clone());
    phone.read_lists_later(
        wanted,
        before.clone(),
        Box::new(move |rows: ListRows| {
            // how long Android's lists took to read, apart from any wait to draw them (0.25.2: "lists filled"
            // counts the wait behind an open conversation too, 34 s on the 6a with nothing slow)
            let read = clock.elapsed().as_millis();
            let fresh = fresh_from(&rows, offset, group);
            // nothing changed since the last load (most starts): nothing written again; a load that read no list
            // (nothing it may read) leaves the kept copy as it was
            let read_any =
                fresh.contacts.is_some() || fresh.lines.is_some() || fresh.convs.is_some();
            let changed = before.as_ref() != Some(&fresh);
            if let Some(dir) = dir.as_ref().filter(|_| read_any && changed) {
                keep_lists(dir, &fresh);
            }
            let failed = rows.failed;
            let _ = slint::invoke_from_event_loop(move || {
                arrived(fresh, clock, quiet, failed, Some(read));
            });
        }),
    );
}

/// A load arrived: taken in and drawn when the tabs are in front (a person's page or a list holds places in the
/// lists, so it waits until they're closed).
/// `quiet`: the start's or coming back's load; when it found nothing changed, nothing is drawn again (no row moves).
fn arrived(
    fresh: Fresh,
    clock: std::time::Instant,
    quiet: bool,
    failed: usize,
    read: Option<u128>,
) {
    let mut slot = Some(fresh);
    more::with_app(|win, phone, u| {
        if let Some(ms) = read {
            phone.log(&format!("time: lists read in {ms} ms"));
        }
        let s = win.get_screen();
        if u.k.opened && s != screen::TABS && s != screen::DEFAULT && s != screen::HELP {
            return;
        }
        let Some(fresh) = slot.take() else {
            return;
        };
        u.loads.busy = false;
        let counts = (
            fresh.contacts.as_ref().map_or(0, Vec::len),
            fresh.lines.as_ref().map_or(0, Vec::len),
            fresh.convs.as_ref().map_or(0, Vec::len),
        );
        let same = LAST_LISTS
            .lock()
            .ok()
            .is_some_and(|l| l.as_ref() == Some(&fresh));
        if !(quiet && same) {
            if let Ok(mut last) = LAST_LISTS.lock() {
                *last = Some(fresh.clone());
            }
            take_lists(u, fresh);
            show_tab(win, phone, u);
            // the copies for other apps kept in step with Talk's contacts (0.25.8), while the switch is on
            if u.k.on(talk_logic::storage::ALSO_PHONE_LIST) {
                storage::keep_mirrors(win, phone, u);
            }
        }
        phone.log(&format!(
            "time: lists filled in {} ms ({} contacts, {} call lines, {} conversations{})",
            clock.elapsed().as_millis(),
            counts.0,
            counts.1,
            counts.2,
            if same { ", unchanged" } else { "" }
        ));
        if failed > 0 {
            phone.log(&format!(
                "lists: Android's contacts couldn't be read {failed} times in this load (the last list kept if every try failed)"
            ));
        }
        if std::mem::take(&mut u.loads.again) {
            load_later(phone, u);
        }
    });
    if let Some(fresh) = slot {
        slint::Timer::single_shot(std::time::Duration::from_millis(400), move || {
            arrived(fresh, clock, quiet, failed, None);
        });
    }
}

/// Takes in what a load read.
fn take_lists(u: &mut Ui, fresh: Fresh) {
    if let Some(list) = fresh.contacts {
        keep_contacts(u, list);
        // a good read: a number still without a name is asked again
        u.asked.borrow_mut().clear();
    }
    if let Some(lines) = fresh.lines {
        u.lines = lines;
    }
    if let Some(convs) = fresh.convs {
        u.convs = convs;
    }
    u.loads.seen = true;
    u.forget_built();
}

fn person_line(u: &Ui, number: &str, title: &str) -> (String, slint::Color, slint::Color) {
    let c = u.contact_for(number);
    let colour = c
        .map(|c| u.colour_of(c))
        .unwrap_or_else(|| talk::colour::automatic(title));
    (
        plenty_ui::people::initial(title),
        col(colour),
        col(plenty_ui::people::ink(colour)),
    )
}

/// One of Plenty Core's icon files by name (`call`, `message`, `person`…), as the shortcuts draw them.
pub(crate) fn icon(name: &str) -> slint::Image {
    slint::Image::load_from_svg_data(plenty_ui::icons::svg(name).unwrap_or_default())
        .unwrap_or_default()
}

/// How lists show a contact (DA-02): their nickname, else their first name, as Settings › Contacts says.
pub(crate) fn short_name(u: &Ui, c: &PhoneContact) -> String {
    let (nick, shown) = talk_logic::people::name_choice(&u.k);
    talk_logic::people::short_name(&c.contact, nick, &shown, u.k.on("start_name_with_surname"))
}

impl Ui {
    /// A number's contact as lists show them (DA-02), if it's someone's.
    fn short_for(&self, number: &str) -> Option<String> {
        self.contact_for(number)
            .map(|c| short_name(self, c))
            .or_else(|| self.looked_up_name(number))
    }
}

/// Draws the tab in front afresh (its lists, a search or a chip changed).
fn show_tab(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui) {
    u.forget_built();
    draw_tab(win, phone, u);
}

/// Rows put into the window's list in place: only the rows that changed are changed, so the list keeps its place and
/// draws only what's new (a load arriving, a pin, a search).
fn put_rows<T: Clone + PartialEq + 'static>(
    now: ModelRc<T>,
    rows: Vec<T>,
    set: impl FnOnce(ModelRc<T>),
) {
    if let Some(vm) = now.as_any().downcast_ref::<VecModel<T>>() {
        if vm.row_count() == rows.len() {
            for (i, r) in rows.into_iter().enumerate() {
                if vm.row_data(i).as_ref() != Some(&r) {
                    vm.set_row_data(i, r);
                }
            }
        } else {
            vm.set_vec(rows);
        }
        return;
    }
    set(model(rows));
}

/// Whether a tab's rows are still the ones drawn for this search and chip (going back to a tab keeps it); else
/// `None`, and what's drawn next is remembered with [`drew`].
fn still_drawn(u: &Ui, win: &TalkWindow, i: usize) -> Option<usize> {
    built_for(u, i, &format!("{}|{}", win.get_search(), win.get_chip()))
}

/// How many rows tab `i` holds when they were built for `key` (its search and chip), else `None`.
fn built_for(u: &Ui, i: usize, key: &str) -> Option<usize> {
    u.built
        .try_borrow()
        .ok()
        .and_then(|b| b.get(i).cloned().flatten())
        .filter(|(k, _)| k == key)
        .map(|(_, n)| n)
}

fn drew(u: &Ui, win: &TalkWindow, i: usize, rows: usize) {
    remember(
        u,
        i,
        format!("{}|{}", win.get_search(), win.get_chip()),
        rows,
    );
}

fn remember(u: &Ui, i: usize, key: String, rows: usize) {
    if let Ok(mut b) = u.built.try_borrow_mut() {
        if let Some(slot) = b.get_mut(i) {
            *slot = Some((key, rows));
        }
    }
}

/// What a tab's rows are built for: its search and its chip (`kind`: the tab, 0 Calls, 1 Messages, 2 Contacts).
struct View {
    search: String,
    chip: i32,
}

/// What a search and a chip found in the texts themselves (T1, 0.25.1), for the search and chip in `key`: the
/// conversations whose texts have the words in them, and the ones the chip picks (Starred, Pictures, Links).
#[derive(Default)]
struct Finds {
    key: String,
    words: std::collections::BTreeSet<i64>,
    chip: std::collections::BTreeSet<i64>,
}

/// Reads what the Messages tab's search and chip find in the texts, unless it was read for them already.
fn read_finds(phone: &dyn AppPhone, u: &Ui, v: &View) {
    let key = format!("{}|{}|{:?}", v.search, v.chip, u.dates);
    if u.finds.borrow().key == key {
        return;
    }
    let threads = |q: plenty_shell::rows::Query| -> std::collections::BTreeSet<i64> {
        phone
            .query(&q)
            .map(|r| talk_logic::rows::threads_from_rows(&r))
            .unwrap_or_default()
    };
    let words = if v.search.is_empty() {
        std::collections::BTreeSet::new()
    } else {
        threads(talk_logic::rows::texts_with_query(&v.search))
    };
    let chip = match v.chip {
        3 => talk_logic::texting::starred_threads(&u.k),
        4 => threads(talk_logic::rows::mms_threads_query()),
        5 => threads(talk_logic::rows::texts_with_query("")),
        6 => match u.dates {
            Some((from, to)) => {
                let mut both = threads(talk_logic::rows::texts_between_query(from, to));
                both.extend(threads(talk_logic::rows::mms_between_query(from, to)));
                both
            }
            None => std::collections::BTreeSet::new(),
        },
        _ => std::collections::BTreeSet::new(),
    };
    *u.finds.borrow_mut() = Finds { key, words, chip };
}

impl View {
    /// The tab as the window shows it (a chip belongs to the tab in front only).
    fn of(win: &TalkWindow, kind: i32) -> View {
        View {
            search: win.get_search().to_lowercase(),
            chip: if win.get_tab_kind() == kind {
                win.get_chip().max(0)
            } else {
                0
            },
        }
    }

    /// A tab as choosing it shows it: no search, the first chip.
    fn chosen() -> View {
        View {
            search: String::new(),
            chip: 0,
        }
    }
}

/// The key a tab chosen just now draws for (`on_tab_chosen` clears the search and the chip).
const CHOSEN_KEY: &str = "|0";

/// Loads ahead (Declan, 23 Dec: "load more than just what you can see, because what if someone scrolls or changes
/// screens straight away"): the tabs not in front are built as choosing one shows it, `page` rows each or all of
/// them; all of them are kept, so choosing that tab straight away draws nothing new.
fn build_others(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui, page: usize) {
    let front = win.get_tab_kind();
    let v = View::chosen();
    let now = phone.now();
    let offset = phone.offset(now);
    let cc = phone.country_code();
    let scam = talk_logic::answers::ScamCheck::new(&u.k);
    for tab in u.tabs.iter().copied() {
        let i = match tab {
            TalkTab::Calls => 0,
            TalkTab::Messages => 1,
            TalkTab::Contacts => 2,
        };
        if i == front || built_for(u, i as usize, CHOSEN_KEY).is_some() {
            continue;
        }
        let n = match tab {
            TalkTab::Calls => {
                let rows = call_rows(u, &v, &scam, &cc, now, offset, page);
                let n = rows.len();
                put_rows(win.get_calls(), rows, |m| win.set_calls(m));
                n
            }
            TalkTab::Messages => {
                let rows = conv_lines(u, &v, &scam, &cc, now, offset, page);
                let n = rows.len();
                put_rows(win.get_conversations(), rows, |m| win.set_conversations(m));
                n
            }
            TalkTab::Contacts => {
                let rows = contact_lines(u, &v, page);
                let n = rows.len();
                put_rows(win.get_contacts(), rows, |m| win.set_contacts(m));
                n
            }
        };
        if page == usize::MAX {
            remember(u, i as usize, CHOSEN_KEY.into(), n);
        }
    }
}

/// The most numbers one lookup asks Android about.
const LOOKUP_AT_MOST: usize = 300;

/// A conversation's number that no contact here has is looked up with Android's PhoneLookup, away from the screen, so
/// a contacts read that failed or missed someone never leaves a bare number where Android knows the name (Declan, 24
/// Dec: Messages showed only numbers, sometimes for a long time). What it finds is drawn at once.
fn ask_names(phone: &dyn AppPhone, u: &Ui) {
    if !u.f.texting() {
        return;
    }
    let Ok(mut asked) = u.asked.try_borrow_mut() else {
        return;
    };
    let mut numbers: Vec<String> = Vec::new();
    for n in u.convs.iter().flat_map(|c| c.numbers.iter()) {
        let d = talk::numbers::digits(n);
        if d.is_empty() || u.contact_for(n).is_some() || asked.contains(&d) {
            continue;
        }
        asked.insert(d);
        numbers.push(n.clone());
        if numbers.len() >= LOOKUP_AT_MOST {
            break;
        }
    }
    if numbers.is_empty() {
        return;
    }
    phone.lookup_names(
        numbers,
        Box::new(|found| {
            let _ = slint::invoke_from_event_loop(move || {
                more::with_app(|win, phone, u| took_names(win, phone, u, found));
            });
        }),
    );
}

/// What Android's lookup found: kept, and the tabs drawn again if a name changed.
fn took_names(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    found: Vec<(String, Option<String>)>,
) {
    let mut changed = 0;
    if let Ok(mut names) = u.looked_up.try_borrow_mut() {
        for (number, name) in found {
            let d = talk::numbers::digits(&number);
            let was = match &name {
                Some(n) => names.insert(d, n.clone()),
                None => names.remove(&d),
            };
            if was != name {
                changed += 1;
            }
        }
    }
    phone.log(&format!("names: {changed} found by Android's lookup"));
    if changed > 0 {
        u.forget_built();
        if win.get_screen() == screen::TABS {
            draw_tab(win, phone, u);
        }
    }
}

/// Draws the tab in front: a tab whose rows are still right for its search and chip keeps them (TF-03).
/// The tab's number as the screen has it (`tab-kind`: 0 Calls, 1 Messages, 2 Contacts).
fn pin_tab(t: TalkTab) -> i32 {
    match t {
        TalkTab::Calls => 0,
        TalkTab::Messages => 1,
        TalkTab::Contacts => 2,
    }
}

fn draw_tab(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui) {
    // the start's first frame: the first page only, the rest once it's drawn
    let page = if u.first_page.get() && u.loads.seen {
        u.first_page.set(false);
        timing::whole_list_after_frame();
        u.forget_built();
        FIRST_PAGE
    } else {
        usize::MAX
    };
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
    // two pinned people with the same short name (two Alexes) show their whole names, so they can be told apart
    let mut shorts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for c in u.contacts.iter().filter(|c| c.contact.starred) {
        *shorts.entry(short_name(u, c)).or_default() += 1;
    }
    let pinned: Vec<PinnedPerson> = u
        .contacts
        .iter()
        .filter(|c| c.contact.starred)
        .take(8)
        .map(|c| {
            let name = c.contact.display(false);
            let colour = u.colour_of(c);
            let short = short_name(u, c);
            PinnedPerson {
                name: if shorts.get(&short).copied().unwrap_or(0) > 1 {
                    name.clone()
                } else {
                    short
                }
                .into(),
                // what a tap does on this tab (0.25.8): "Call Sarah", "Message Sarah", "Open Sarah"
                spoken: fill(
                    talk_logic::lists::pinned_tap_word(pin_tab(tab), u.f),
                    &[&name],
                )
                .into(),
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
    put_rows(win.get_pinned(), pinned, |m| win.set_pinned(m));
    match tab {
        TalkTab::Calls => {
            win.set_tab_kind(0);
            win.set_tab_title(w("talk_calls").into());
            win.set_search_hint(w("talk_search_calls").into());
            win.set_main_label(w("talk_dialpad").into());
            if !phone.holds(Role::Dialer) {
                win.set_off_title(w("talk_phone_off_title").into());
                win.set_off_card(fill("talk_phone_off", &[app]).into());
                win.set_off_button(together(&fill("talk_use_for_calls", &[app])));
            }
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
            let scam = talk_logic::answers::ScamCheck::new(&u.k);
            let shown = still_drawn(u, win, 0).unwrap_or_else(|| {
                let calls = call_rows(u, &View::of(win, 0), &scam, &cc, now, offset, page);
                let n = calls.len();
                put_rows(win.get_calls(), calls, |m| win.set_calls(m));
                if page == usize::MAX {
                    drew(u, win, 0, n);
                }
                n
            });
            // Call back later (T9): each one due, first
            let call_icon = || {
                slint::Image::load_from_svg_data(plenty_ui::icons::svg("call").unwrap_or_default())
                    .unwrap_or_default()
            };
            let due: Vec<NeedRow> = call_later::due_rows(phone, u)
                .into_iter()
                .map(|(text, _)| NeedRow {
                    icon: call_icon(),
                    text: text.into(),
                    button: w("talk_call").into(),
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
            win.set_needs(model(due.into_iter().chain(needs).collect()));
            if u.lines.is_empty() {
                win.set_empty_line(together(&w("talk_calls_empty")));
                win.set_empty_button(w("talk_open_dialpad").into());
            } else if shown == 0 {
                win.set_empty_line(together(&w("talk_no_calls_match")));
                win.set_empty_button(SharedString::new());
            } else {
                win.set_empty_line(SharedString::new());
            }
        }
        TalkTab::Messages => {
            win.set_tab_kind(1);
            win.set_tab_title(w("talk_messages").into());
            win.set_search_hint(w("talk_search_messages").into());
            win.set_main_label(w("talk_start_conversation").into());
            if !phone.holds(Role::Sms) {
                win.set_off_title(w("talk_texting_off_title").into());
                win.set_off_card(fill("talk_texting_off", &[app]).into());
                win.set_off_button(together(&fill("talk_use_for_texts", &[app])));
            }
            let archived: Vec<i64> =
                u.k.get(talk_logic::takeover::TEXTS_FILE, "archived")
                    .and_then(|v| serde_json::from_value(v).ok())
                    .unwrap_or_default();
            // All, Unread and Read (TD-04), once there are conversations
            if !u.convs.is_empty() {
                win.set_chips(model(
                    MESSAGE_CHIPS
                        .iter()
                        .map(|k| SharedString::from(w(k)))
                        .collect(),
                ));
            }
            if !archived.is_empty() {
                win.set_archive_label(
                    fill("talk_archived_row", &[&archived.len().to_string()]).into(),
                );
            }
            let cc = phone.country_code();
            let scam = talk_logic::answers::ScamCheck::new(&u.k);
            read_finds(phone, u, &View::of(win, 1));
            let shown = still_drawn(u, win, 1).unwrap_or_else(|| {
                let convs = conv_lines(u, &View::of(win, 1), &scam, &cc, now, offset, page);
                let n = convs.len();
                put_rows(win.get_conversations(), convs, |m| win.set_conversations(m));
                if page == usize::MAX {
                    drew(u, win, 1, n);
                }
                n
            });
            if u.convs.iter().all(|c| archived.contains(&c.thread)) {
                win.set_empty_line(together(&w("talk_messages_empty")));
                win.set_empty_button(w("talk_start_conversation").into());
            } else if shown == 0 {
                win.set_empty_line(together(&w("talk_no_texts_match")));
                win.set_empty_button(SharedString::new());
            } else {
                win.set_empty_line(SharedString::new());
            }
        }
        TalkTab::Contacts => {
            win.set_tab_kind(2);
            win.set_tab_title(w("talk_contacts").into());
            win.set_search_hint(w("talk_search_contacts").into());
            win.set_main_label(w("talk_add_contact").into());
            // without Android's contacts permission the list can only be empty: say so, with the one button that asks
            if !phone.has_permission(READ_CONTACTS) {
                win.set_off_title(w("talk_contacts_off_title").into());
                win.set_off_card(fill("talk_contacts_off", &[app]).into());
                win.set_off_button(together(&w("talk_allow_contacts")));
            } else if let Some((title, line)) = people::tidy_banner(phone, u) {
                // contact cleanup (T16): a suggestion every so often, never a change
                win.set_off_title(title.into());
                win.set_off_card(line.into());
                win.set_off_button(w("talk_tidy_review").into());
            }
            let chips: Vec<SharedString> = contact_chips(u)
                .into_iter()
                .map(|(name, _)| name.into())
                .collect();
            let search = win.get_search().to_lowercase();
            my_card::show(win, u);
            let shown = still_drawn(u, win, 2).unwrap_or_else(|| {
                let lines = contact_lines(u, &View::of(win, 2), page);
                let n = lines.len();
                put_rows(win.get_contacts(), lines, |m| win.set_contacts(m));
                if page == usize::MAX {
                    drew(u, win, 2, n);
                }
                n
            });
            let nobody = u.contacts.is_empty();
            // no chips while there's nobody (one line and one button: Standard §5.1)
            win.set_chips(model(if nobody { Vec::new() } else { chips }));
            if shown == 0 && search.is_empty() && win.get_chip() <= 0 {
                win.set_empty_line(together(&w("talk_contacts_empty")));
                win.set_empty_button(w("talk_add_contact").into());
            } else if shown == 0 {
                win.set_empty_line(together(&w("talk_no_contacts_match")));
                win.set_empty_button(SharedString::new());
            } else {
                win.set_empty_line(SharedString::new());
            }
        }
    }
    // the lists aren't read yet (a first start, nothing kept): no "nothing here" until they are
    if u.loads.busy && !u.loads.seen {
        win.set_empty_line(SharedString::new());
        win.set_empty_button(SharedString::new());
    }
    // the other tabs, built once this frame is up (only what isn't built for them already)
    if page == usize::MAX && u.tabs.len() > 1 {
        timing::others_after_frame();
    }
    ask_names(phone, u);
    if page == usize::MAX && tab == TalkTab::Messages {
        check_names(phone, u);
    }
}

/// The Screens and phone check (a debug build only): the Messages tab as drawn, its rows showing a bare number, and
/// how many of those Android has a name for (it must be none). Logged as "check: names in Messages: …".
fn check_names(phone: &dyn AppPhone, u: &Ui) {
    if !phone.package().ends_with(".debug") {
        return;
    }
    let rows = u.convs.len();
    let bare: Vec<String> = u
        .convs
        .iter()
        .flat_map(|c| c.numbers.iter())
        .filter(|n| !talk::numbers::digits(n).is_empty() && u.short_for(n).is_none())
        .take(LOOKUP_AT_MOST)
        .cloned()
        .collect();
    let at = timing::since_start();
    let count = bare.len();
    phone.lookup_names(
        bare,
        Box::new(move |found| {
            let known = found.iter().filter(|(_, name)| name.is_some()).count();
            let _ = slint::invoke_from_event_loop(move || {
                more::with_app(|_win, phone, _u| {
                    phone.log(&format!(
                        "check: names in Messages: {rows} conversations, {count} bare numbers, {known} of them \
                         named by Android ({at} ms after the start)"
                    ));
                });
            });
        }),
    );
}

/// The Messages tab's rows for a search and chip: `page` of them at most.
fn conv_lines(
    u: &Ui,
    v: &View,
    scam: &talk_logic::answers::ScamCheck,
    cc: &str,
    now: i64,
    offset: i64,
    page: usize,
) -> Vec<ConvLine> {
    // drafts and group names (0.25.1), read once for the whole list
    let drafts = talk_logic::texting::drafts(&u.k);
    let group_names = talk_logic::texting::group_names(&u.k);
    conv_indexes_in(u, v)
        .into_iter()
        .take(page)
        .filter_map(|i| u.convs.get(i).map(|c| (i, c)))
        .map(|(at, c)| {
            let names: Vec<String> = c
                .numbers
                .iter()
                .map(|n| {
                    u.short_for(n)
                        .unwrap_or_else(|| talk::numbers::format_au(n))
                })
                .collect();
            let key = talk_logic::texting::draft_key(c.thread, &c.numbers);
            let title = match group_names.get(&key) {
                Some(name) if c.numbers.len() > 1 => name.clone(),
                _ => names.join(", "),
            };
            // TD-02: nothing, the first line or all of it, as Settings › Messages says; a draft says so first
            let preview = match drafts.get(&key) {
                Some(d) => fill("talk_draft_line", &[d.lines().next().unwrap_or("")]),
                None => talk_logic::people::preview(&u.k, &c.snippet),
            };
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
                selected: selecting::is_chosen(u, 1, at),
                spoken: if c.read {
                    format!("{title}: {}", c.snippet)
                } else {
                    format!("{title}, {}: {}", w("talk_unread_chip"), c.snippet)
                }
                .into(),
                title: title.into(),
                snippet: preview.into(),
                time: if day_label(c.date, now, offset) == w("talk_today") {
                    time_label(c.date, offset)
                } else {
                    day_label(c.date, now, offset)
                }
                .into(),
                count: if !c.read && c.unread > 0 {
                    c.unread.to_string().into()
                } else {
                    SharedString::new()
                },
                count_spoken: if !c.read && c.unread > 0 {
                    fill("talk_new_count", &[&c.unread.to_string()]).into()
                } else {
                    SharedString::new()
                },
                unread: !c.read,
                initial: initial.into(),
                colour,
                ink,
                code: code.into(),
                warning: if c.numbers.len() == 1 {
                    c.numbers
                        .first()
                        .map(|n| {
                            talk_logic::answers::verdict_words(&scam.verdict(
                                cc,
                                n,
                                u.name_for(n).is_some(),
                            ))
                        })
                        .unwrap_or_default()
                        .into()
                } else {
                    SharedString::new()
                },
            }
        })
        .collect()
}

/// The Contacts tab's rows for a search and chip: `page` of them at most.
fn contact_lines(u: &Ui, v: &View, page: usize) -> Vec<ContactLine> {
    let surname = u.k.on("start_name_with_surname");
    let mut last = String::new();
    contact_indexes_in(u, v)
        .into_iter()
        .take(page)
        .filter_map(|i| u.contacts.get(i).map(|c| (i, c)))
        .map(|(at, c)| {
            let name = c.contact.display(surname);
            // DA-02: the short name, with the whole name under it when it says more
            let short = short_name(u, c);
            let letter = plenty_ui::people::letter(&name);
            let head = if letter != last {
                last = letter.clone();
                letter
            } else {
                String::new()
            };
            let colour = u.colour_of(c);
            ContactLine {
                selected: selecting::is_chosen(u, 2, at),
                line: if short != name {
                    name.clone()
                } else {
                    c.contact.groups.first().cloned().unwrap_or_default()
                }
                .into(),
                title: short.into(),
                initial: plenty_ui::people::initial(&name).into(),
                colour: col(colour),
                ink: col(plenty_ui::people::ink(colour)),
                head: head.into(),
                emergency: talk_logic::people::is_emergency(&c.contact),
            }
        })
        .collect()
}

/// The Calls tab's rows for its chip and search (TF-02: each number's name from the index, the scam check made once).
fn call_rows(
    u: &Ui,
    v: &View,
    scam: &talk_logic::answers::ScamCheck,
    cc: &str,
    now: i64,
    offset: i64,
    page: usize,
) -> Vec<CallLine> {
    let mut last_head = String::new();
    call_indexes_in(u, v)
        .into_iter()
        .take(page)
        .filter_map(|i| u.lines.get(i).map(|g| (i, g)))
        .filter_map(|(at, g)| {
            let c = g.first()?;
            let known = u.short_for(&c.number);
            let warning =
                talk_logic::answers::verdict_words(&scam.verdict(cc, &c.number, known.is_some()));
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
                selected: selecting::is_chosen(u, 0, at),
                title: format!("{title}{count}").into(),
                // what kind of call and when, never the number (0.25.0): an outgoing call no one answered is
                // "No answer", never missed
                line: format!(
                    "{} · {}",
                    talk_logic::lists::call_kind_words(c.kind, c.duration),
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
                    } else {
                        let kind = talk_logic::lists::call_kind_words(c.kind, c.duration);
                        words.push_str(&format!(", {kind}"));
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
        .collect()
}

/// The Calls tab's chips (0.20.4's call history filter).
const CALL_CHIPS: [&str; 4] = [
    "talk_all",
    "talk_missed_calls_chip",
    "talk_incoming_chip",
    "talk_outgoing_chip",
];

/// The Messages tab's chips (TD-04): All (the default), Unread and Read.
// with Starred, Pictures and Links (T1, 0.25.1)
// and Dates (from a day, up to a day, or between two)
const MESSAGE_CHIPS: [&str; 7] = [
    "talk_all",
    "talk_unread_chip",
    "talk_read_chip",
    "talk_starred_chip",
    "talk_pictures_chip",
    "talk_links_chip",
    "talk_dates_chip",
];

/// The Dates chip's place in [`MESSAGE_CHIPS`].
const DATES_CHIP: i32 = 6;

/// The call lines the Calls tab shows now (its chip and the search), as places in `u.lines`.
fn call_indexes(u: &Ui, win: &TalkWindow) -> Vec<usize> {
    call_indexes_in(u, &View::of(win, 0))
}

fn call_indexes_in(u: &Ui, v: &View) -> Vec<usize> {
    use talk::records::call_type;
    let (search, chip) = (v.search.as_str(), v.chip);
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
                        .contains(search)
                    || talk::numbers::dial_match(search, "", &c.number).is_some())
        })
        .map(|(i, _)| i)
        .collect()
}

/// The conversations the Messages tab shows now (not archived, and the search), as places in `u.convs`.
fn conv_indexes(u: &Ui, win: &TalkWindow) -> Vec<usize> {
    conv_indexes_in(u, &View::of(win, 1))
}

fn conv_indexes_in(u: &Ui, v: &View) -> Vec<usize> {
    let archived: Vec<i64> =
        u.k.get(talk_logic::takeover::TEXTS_FILE, "archived")
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
    let (search, chip) = (v.search.as_str(), v.chip);
    let pinned = talk_logic::pages::pinned_conversations(&u.k);
    let finds = u.finds.borrow();
    let mut out: Vec<usize> = u
        .convs
        .iter()
        .enumerate()
        .filter(|(_, c)| !archived.contains(&c.thread))
        .filter(|(_, c)| match chip {
            1 => !c.read,
            2 => c.read,
            3..=6 => finds.chip.contains(&c.thread),
            _ => true,
        })
        .filter(|(_, c)| {
            search.is_empty()
                || c.snippet.to_lowercase().contains(search)
                || finds.words.contains(&c.thread)
                || c.numbers.iter().any(|n| {
                    u.name_for(n)
                        .is_some_and(|name| name.to_lowercase().contains(search))
                        || talk::numbers::dial_match(search, "", n).is_some()
                })
        })
        .map(|(i, _)| i)
        .collect();
    // the order chosen in Settings › Texts (T4, 0.25.1): unread first until they're read (TD-03, the default),
    // newest first, or people in your contacts first; pinned ones near the top (0.20.4), each still newest first
    let sort = u.k.text(talk_logic::texting::SORT);
    out.sort_by_key(|i| {
        let c = u.convs.get(*i);
        let unread = c.is_some_and(|c| !c.read);
        let pin = c.is_some_and(|c| pinned.contains(&c.thread));
        let known = c.is_some_and(|c| c.numbers.iter().all(|n| u.name_for(n).is_some()));
        talk_logic::texting::sort_key(&sort, unread, pin, known)
    });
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
    contact_indexes_in(u, &View::of(win, 2))
}

fn contact_indexes_in(u: &Ui, v: &View) -> Vec<usize> {
    let search = v.search.as_str();
    let surname = u.k.on("start_name_with_surname");
    let chips = contact_chips(u);
    let chip = chips.get(v.chip as usize).and_then(|c| c.1.clone());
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
                || c.contact.display(surname).to_lowercase().contains(search)
                || c.contact.nickname.to_lowercase().contains(search)
                || c.contact
                    .phones
                    .iter()
                    .any(|p| talk::numbers::dial_match(search, "", &p.value).is_some())
        })
        .map(|(i, _)| i)
        .collect()
}

fn show_dialpad(win: &TalkWindow, u: &Ui) {
    win.set_dial_number(u.dial.clone().into());
    win.set_dial_hidden(u.k.on("hide_dialpad_numbers"));
    win.set_dial_dots("\u{2022}".repeat(u.dial.chars().count()).into());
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
                matches.push(DialMatch {
                    name: name.clone().into(),
                    number: p.value.clone().into(),
                    initial: plenty_ui::people::initial(&name).into(),
                    colour: col(colour),
                    ink: col(plenty_ui::people::ink(colour)),
                    spoken: format!("{name}, {}", p.value).into(),
                    ..DialMatch::default()
                });
            }
        }
    }
    let more = matches.len().saturating_sub(3);
    matches.truncate(3);
    // "2 more · keep typing", never a bare "+2" (handover page 73)
    win.set_dial_more(if more > 0 {
        fill("talk_dial_more", &[&talk_logic::bulk::count(more)]).into()
    } else {
        SharedString::new()
    });
    win.set_dial_matches(model(matches));
}

/// The Dates chip (T1, 0.25.1): from a day, up to a day, between two days, or any date again.
fn ask_dates(win: &TalkWindow, phone: &dyn AppPhone) {
    let options = talk_logic::texting::DATE_CHOICES
        .iter()
        .map(|k| w(k))
        .collect();
    let now = phone.now();
    let (today, _) = talk_logic::scheduled::parts(now, phone.offset(now));
    shared_rows::choose(
        win,
        &w("talk_dates_title"),
        options,
        move |w, p, s, i| match i {
            0 => pick_day(p, today, |w, p, u, d| show_dates(w, p, u, Some(d), None)),
            1 => pick_day(p, today, |w, p, u, d| show_dates(w, p, u, None, Some(d))),
            2 => pick_day(p, today, move |w, p, _u, first| {
                w.set_undo_label(SharedString::new());
                w.set_message(talk_logic::w("talk_dates_last_day").into());
                pick_day(p, today, move |w, p, u, last| {
                    show_dates(w, p, u, Some(first), Some(last));
                });
            }),
            _ => {
                s.dates = None;
                w.set_chip(0);
                show_tab(w, p, s);
            }
        },
    );
}

/// Android's date picker, open on `today`; `then` gets the day picked (nothing when it's closed).
fn pick_day(
    phone: &dyn AppPhone,
    today: (i32, u32, u32),
    then: impl FnOnce(&TalkWindow, &dyn AppPhone, &mut Ui, (i32, u32, u32)) + Send + 'static,
) {
    phone.pick_date(
        today,
        Box::new(move |d| {
            if let Some(d) = d {
                people::later(move |w, p, u| then(w, p, u, d));
            }
        }),
    );
}

/// The Messages tab with only the conversations that have texts in those days (the days the other way round if the
/// last was picked first).
fn show_dates(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    first: Option<(i32, u32, u32)>,
    last: Option<(i32, u32, u32)>,
) {
    let (first, last) = match (first, last) {
        (Some(a), Some(b)) if b < a => (Some(b), Some(a)),
        other => other,
    };
    let offset = |x: i64| phone.offset(x);
    u.dates = Some(talk_logic::texting::day_range(first, last, offset));
    win.set_chip(DATES_CHIP);
    show_tab(win, phone, u);
}

/// A text went from the box: the box empties and the conversation's draft goes (by its thread and by its numbers,
/// for one that had no thread yet).
pub(crate) fn draft_sent(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, c: &Conversation) {
    win.set_draft(SharedString::new());
    let now = phone.now();
    for key in [
        talk_logic::texting::draft_key(c.thread, &c.numbers),
        talk_logic::texting::draft_key(0, &c.numbers),
    ] {
        talk_logic::texting::set_draft(&u.k, &key, "", now);
    }
}

/// A text or picture message on screen: when, mine, words, picture, id (picture messages' ids negative).
type ShownText = (i64, bool, String, Option<slint::Image>, i64);

/// A suggestion chip under a text (X11; Talk's own since 0.25.8, [`talk_logic::suggest`]): Copy puts the code or link
/// on the clipboard, Add to calendar offers the event, filled in, to the phone's calendar apps, Open in Maps hands the
/// address to a maps app (Plenty Maps first), and Add to To Do and Save to Notes hand the words to the app chosen in
/// Android's share sheet. Nothing is saved anywhere until that app saves it.
fn suggestion_chosen(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    _u: &mut Ui,
    action: talk_logic::suggest::Action,
) {
    use talk_logic::suggest::Action;
    match action {
        Action::Copy(words) => {
            phone.copy_text(&w("talk_message"), &words);
            win.set_undo_label(SharedString::new());
            win.set_message(w("talk_copied").into());
        }
        Action::Calendar(e) => {
            let (start, end) = talk_logic::suggest::event_ms(&e, phone.offset(phone.now()));
            phone.add_event(&e.title, start, end, e.all_day, &e.place);
        }
        Action::Maps(place) => {
            let q: String = place
                .chars()
                .map(|ch| if ch == ' ' { '+' } else { ch })
                .filter(|ch| !matches!(ch, '&' | '#' | '?'))
                .collect();
            phone.hand_to(&["org.plentysoftware.maps"], &format!("geo:0,0?q={q}"));
        }
        Action::Todo(words) | Action::Notes(words) => phone.share_words(&w("talk_share"), &words),
    }
}

fn open_conversation(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, c: Conversation) {
    // another conversation: its own search starts closed
    let same = u
        .thread
        .as_ref()
        .is_some_and(|t| t.thread == c.thread && t.numbers == c.numbers);
    if !same {
        // another conversation: its voice message stops (T11)
        voice::stop(win, phone);
        win.set_conv_searching(false);
        win.set_conv_search(SharedString::new());
        // its own draft, kept on this phone in the encrypted store (0.25.1)
        let key = talk_logic::texting::draft_key(c.thread, &c.numbers);
        win.set_draft(talk_logic::texting::draft(&u.k, &key).into());
    }
    let now = phone.now();
    let offset = phone.offset(now);
    let text_rows = phone
        .query(&talk_logic::rows::thread_texts_query(c.thread))
        .unwrap_or_default();
    let texts = talk_logic::rows::texts_from_rows(&text_rows);
    // the line under each sent text (0.25.0): its box and its delivery report
    let delivery = talk_logic::rows::text_delivery(&text_rows);
    let boxes: std::collections::HashMap<i64, i64> = texts.iter().map(|t| (t.id, t.kind)).collect();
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
    u.mms_waiting.clear();
    voice::forget_parts();
    // a picture message not downloaded yet is the app's own notice, never a bubble from the person (0.25.0,
    // Declan): what it is, why it failed if it did, and Download or Try again
    u.k.reread(talk_logic::sent::MMS_FAILED);
    // contacts sent in picture messages (0.25.8): each message's cards, by its key, to show and to save
    let mut cards: std::collections::HashMap<i64, (String, String)> =
        std::collections::HashMap::new();
    let mut card_bytes: std::collections::HashMap<i32, Vec<u8>> = std::collections::HashMap::new();
    let mut notices: std::collections::HashMap<i64, (String, String, bool)> =
        std::collections::HashMap::new();
    for m in mms.iter().skip(skip) {
        if let Some(w8) = &m.waiting {
            // not fetched yet: a tap fetches it
            let key = i32::try_from(-m.id).unwrap_or(0);
            u.mms_waiting.insert(key, w8.clone());
            let why = u.k.get(talk_logic::sent::MMS_FAILED, &w8.1);
            let why = why.as_ref().and_then(|v| v.as_str()).map(w);
            let notice = match why {
                Some(why) => (
                    format!("{} · {why}", w("talk_mms_failed")),
                    w("talk_mms_try_again"),
                    true,
                ),
                None if u.mms_downloading.contains(&key) => {
                    (w("talk_mms_downloading"), String::new(), false)
                }
                None => (w("talk_mms_waiting"), w("talk_mms_download"), false),
            };
            notices.insert(-m.id, notice);
            shown.push((m.date, false, String::new(), None, -m.id));
            continue;
        }
        let parts = phone
            .query(&talk_logic::rows::mms_parts_query(m.id))
            .map(|r| talk_logic::rows::mms_parts_from_rows(&r))
            .unwrap_or_default();
        let words: Vec<String> = parts
            .iter()
            .filter(|p| p.content_type.starts_with("text/plain"))
            .map(|p| p.text.clone())
            .collect();
        // a voice message (T11): drawn with its waveform, played and turned into words here
        if let Some(part) = parts
            .iter()
            .find(|p| talk_logic::voice::is_voice(&p.content_type))
        {
            voice::note(i32::try_from(-m.id).unwrap_or(0), part.id);
        }
        let sent_cards: Vec<u8> = parts
            .iter()
            .filter(|p| talk_logic::card_share::is_card(&p.content_type, &p.name))
            .filter_map(|p| {
                phone.read_bytes(&format!("content://mms/part/{}", p.id), 2 * 1024 * 1024)
            })
            .flat_map(|mut b| {
                b.push(b'\n');
                b
            })
            .collect();
        if !sent_cards.is_empty() {
            let people = talk::vcard::read(&String::from_utf8_lossy(&sent_cards));
            if let Some(line) = talk_logic::card_share::shown(&people) {
                cards.insert(-m.id, line);
                card_bytes.insert(i32::try_from(-m.id).unwrap_or(0), sent_cards);
            }
        }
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
    // Search in conversation: only the texts with the words
    let find = win.get_conv_search().to_lowercase();
    if win.get_conv_searching() && !find.trim().is_empty() {
        shown.retain(|x| x.2.to_lowercase().contains(find.trim()));
    }
    let mut last = String::new();
    // its scheduled texts after them, dimmed, each with its time (0.24.6: a tap changes the time, sends it now or
    // cancels it)
    // read from the disk again: one sent in the background since (the alarm) is gone, not left showing "Sends …"
    // (Pixel 3a, 25 Dec)
    u.k.reread(talk_logic::scheduled::FILE);
    let waiting: Vec<talk_logic::scheduled::Scheduled> = talk_logic::scheduled::all(&u.k)
        .into_iter()
        .filter(|x| x.thread == c.thread || (x.thread == 0 && x.numbers == c.numbers))
        .collect();
    // the newest sent text's line, and every failed one's
    let statuses: Vec<Option<talk_logic::sent::Status>> = shown
        .iter()
        .map(|x| {
            let in_box = boxes.get(&x.4).copied().filter(|_| x.1 && x.4 > 0)?;
            talk_logic::sent::status(in_box, delivery.get(&x.4).copied().unwrap_or(-1))
        })
        .collect();
    let lines = talk_logic::sent::shown_lines(&statuses);
    let more = talk_logic::wordings::more(&u.k);
    // starred texts show a star by their time (T7, 0.25.1)
    let stars: std::collections::BTreeSet<i64> = talk_logic::texting::starred(&u.k)
        .into_iter()
        .map(|s| s.id)
        .collect();
    let mut bubbles: Vec<Bubble> = shown
        .into_iter()
        .zip(lines)
        .map(|((date, mine, body, picture, id), line)| {
            let t = talk::records::Text {
                id,
                date,
                body,
                kind: if mine { 2 } else { 1 },
                ..talk::records::Text::default()
            };
            let notice = notices.contains_key(&t.id);
            let (notice_line, notice_action, notice_failed) =
                notices.get(&t.id).cloned().unwrap_or_default();
            let card = cards.get(&t.id).cloned();
            let status = match line.map(talk_logic::sent::line) {
                Some((key, failed)) => (w(key), failed),
                None => (String::new(), false),
            };
            let day = day_label(t.date, now, offset);
            let head = if day != last {
                last = day.clone();
                day
            } else {
                String::new()
            };
            // the carrier's voicemail and missed-call notices say so by their time (0.24.8); what a voicemail says
            // in words shows on the Voicemail page only, never here (Declan, 25 Dec)
            let time = time_label(t.date, offset);
            let carrier = talk::notices::read_with(&t.body, &more);
            let time = match carrier.filter(|_| t.kind == 1) {
                Some(n) if n.kind == talk::notices::Kind::Voicemail => {
                    format!("{time} · {}", w("talk_voicemail"))
                }
                Some(_) => format!("{time} · {}", w("talk_missed_call")),
                None => time,
            };
            let time = if stars.contains(&t.id) {
                format!("★ {time}")
            } else {
                time
            };
            // Reply to this's quote line shows as a quote above the words; a few emoji alone show big (0.25.1)
            let (quote, words) = talk_logic::texting::split_quote(&t.body)
                .unwrap_or_else(|| (String::new(), t.body.clone()));
            Bubble {
                has_picture: picture.is_some(),
                picture: picture.unwrap_or_default(),
                big: talk_logic::texting::emoji_only(&words),
                quote: quote.into(),
                text: words.into(),
                mine: t.kind != 1,
                time: time.into(),
                head: head.into(),
                reactions: found
                    .on_message
                    .get(&t.id)
                    .map(|r| r.join(" "))
                    .unwrap_or_default()
                    .into(),
                key: i32::try_from(t.id).unwrap_or(0),
                scheduled: false,
                notice,
                notice_line: notice_line.into(),
                notice_action: notice_action.into(),
                notice_failed,
                status: status.0.into(),
                status_failed: status.1,
                card: card.is_some(),
                card_name: card.as_ref().map(|c| c.0.as_str()).unwrap_or("").into(),
                card_line: card.as_ref().map(|c| c.1.as_str()).unwrap_or("").into(),
                ..Bubble::default()
            }
        })
        .collect();
    for b in &mut bubbles {
        voice::fill_bubble(phone, u, b);
    }
    SCHEDULED_SHOWN.with(|v| *v.borrow_mut() = waiting.iter().map(|x| x.id).collect());
    for (i, x) in waiting.iter().enumerate() {
        let at = talk_logic::lists::mid_sentence(&lists::when_words(phone, x.at));
        bubbles.push(Bubble {
            text: x.body.clone().into(),
            mine: true,
            time: fill("talk_scheduled_for", &[&at]).into(),
            head: if i == 0 {
                w("talk_scheduled").into()
            } else {
                SharedString::new()
            },
            key: i32::try_from(i).unwrap_or(0),
            scheduled: true,
            ..Bubble::default()
        });
    }
    let title: Vec<String> = c
        .numbers
        .iter()
        .map(|n| u.name_for(n).unwrap_or_else(|| talk::numbers::format_au(n)))
        .collect();
    let first = c.numbers.first().cloned().unwrap_or_default();
    let (_, colour, _) = person_line(u, &first, &title.join(", "));
    win.set_person_colour(colour);
    // a look for this person (N1), when it's one person in Contacts and it's on
    let (lookup, their) = match (c.numbers.len(), u.contact_for(&first)) {
        (1, Some(pc)) => (pc.lookup.clone(), u.colour_of(pc)),
        _ => (String::new(), 0),
    };
    show_look(win, u, &lookup, their);
    // a group's name on this phone (T23, 0.25.1), else everyone in it
    let key = talk_logic::texting::draft_key(c.thread, &c.numbers);
    let named = talk_logic::texting::group_name(&u.k, &key);
    let group = c.numbers.len() > 1;
    let shown_title = if group && !named.is_empty() {
        named
    } else {
        title.join(", ")
    };
    win.set_conv_title(shown_title.as_str().into());
    // the first time a group conversation opens as one group (group texts as picture messages, on by default):
    // everyone in it sees each other's numbers, said once
    if group
        && !same
        && u.k.on("send_group_message_mms")
        && !talk_logic::texting::group_noted(&u.k, &key, now)
    {
        win.set_undo_label(SharedString::new());
        win.set_message(w("talk_group_numbers_note").into());
    }
    // the person's picture in the top bar (Plenty Core 0.34.1): their photo, else their initial on their colour
    let alone = c.numbers.len() == 1;
    let (initial, colour, ink) = person_line(u, &first, &title.join(", "));
    win.set_conv_initial(initial.into());
    win.set_conv_colour(colour);
    win.set_conv_ink(ink);
    let photo = if alone {
        u.contact_for(&first)
            .and_then(|pc| more::photo_of(phone, &pc.contact.id))
            .and_then(|b| more::image_of(&b, 96))
    } else {
        None
    };
    win.set_conv_has_photo(photo.is_some());
    win.set_conv_photo(photo.unwrap_or_default());
    win.set_conv_line(talk::numbers::format_au(&first).into());
    // a new conversation, or a newer message in this one: the list goes to its end (0.25.1, Declan's 6a)
    let newest = bubbles.last().map(|b| b.key);
    if !same || newest != u.conv_newest {
        win.set_conv_to_end(win.get_conv_to_end().wrapping_add(1));
    }
    u.conv_newest = newest;
    // X11 (0.25.5): what the newest text that came in can go into, under it; found on this phone only
    let newest_in = bubbles
        .iter()
        .rposition(|b| !b.mine && !b.notice && !b.scheduled && !b.text.is_empty());
    let said = newest_in
        .and_then(|i| bubbles.get(i))
        .map(|b| b.text.to_string())
        .unwrap_or_default();
    // 0.25.8: Talk's own chips (codes scored, links, events only when fairly sure); none on the carrier's missed-call
    // and voicemail notices
    let said = if talk::notices::read_with(&said, &more).is_some() {
        String::new()
    } else {
        said
    };
    let saved = u.contact_for(&first).is_some();
    let from = talk_logic::suggest::From {
        name: if alone { shown_title.as_str() } else { "" },
        business: alone && talk_logic::suggest::business(&first, saved),
        now_ms: now,
        offset_ms: phone.offset(now),
    };
    let codes_on = u.k.on_in(talk::settings::MESSAGE_EXTRAS, "copy_codes");
    let offers = talk_logic::suggest::offers(&said, from, codes_on);
    let chips: Vec<SuggestionChip> = offers
        .iter()
        .map(|c| SuggestionChip {
            id: c.id.as_str().into(),
            label: c.label.as_str().into(),
        })
        .collect();
    let at = match (newest_in, chips.is_empty()) {
        (Some(i), false) => i32::try_from(i).unwrap_or(-1),
        _ => -1,
    };
    CHIPS.with(|t| *t.borrow_mut() = offers);
    CARDS_SHOWN.with(|t| *t.borrow_mut() = card_bytes);
    win.set_chips_at(at);
    win.set_conv_chips(model(chips));
    win.set_bubbles(model(bubbles));
    // 0.20.4's five until the person changes the list; none when quick replies are off (DA-04)
    let replies = if u.k.on(talk::settings::QUICK_REPLIES_ON) {
        lists::replies(u)
    } else {
        Vec::new()
    };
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
    // and the list shows it read straight away (TD-03), before Android's store is read again
    let mut now_read = false;
    for x in u.convs.iter_mut() {
        if x.thread == c.thread && c.thread > 0 && (!x.read || x.unread > 0) {
            x.read = true;
            x.unread = 0;
            now_read = true;
        }
    }
    if now_read {
        u.forget_built();
    }
    // in at most two rows that fit, the rest under More (0.24.8); a window not drawn yet counts as a narrow phone's
    let room = win.get_conv_room();
    let room = if room < 200.0 { 328.0 } else { room };
    let (one, two, more) = talk_logic::lists::reply_rows(&replies, room);
    let place = |v: Vec<usize>| model(v.into_iter().map(|i| i as i32).collect());
    win.set_replies_one(place(one));
    win.set_replies_two(place(two));
    win.set_replies_more(more);
    win.set_quick_replies(model(replies.into_iter().map(SharedString::from).collect()));
    win.set_draft_hint(w("talk_text_message").into());
    win.set_can_call(u.f.calls());
    win.set_can_text(u.f.texting());
    // a number the scam check flags: a warning card above the texts, with Not a scam (0.24.8, the look audit)
    let warning = match c.numbers.as_slice() {
        [n] => {
            let scam = talk_logic::answers::ScamCheck::new(&u.k);
            let known = u.name_for(n).is_some();
            let v = scam.verdict(&phone.country_code(), n, known);
            talk_logic::answers::verdict_words(&v)
        }
        _ => String::new(),
    };
    win.set_conv_warning(warning.into());
    // a text being forwarded goes in the box of the conversation chosen for it
    if let Some(text) = u.more.forward.take() {
        win.set_draft(text.into());
    }
    // where Back goes: the trail, or where a new trail was opened from
    if arrive(win, u, &nav::Step::Conversation(c.clone())) {
        u.before_sub = win.get_screen();
    }
    u.thread = Some(c);
    menus::set_conversation_more(win, phone, u);
    mark_beside(win);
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

/// A group's label on a contact's page.
fn detail_group(label: &str) -> DetailLine {
    DetailLine {
        label: w(label).into(),
        group: true,
        ..detail_row()
    }
}

/// A plain row on a contact's page.
fn detail_row() -> DetailLine {
    DetailLine {
        label: SharedString::new(),
        value: SharedString::new(),
        kind: SharedString::new(),
        action: SharedString::new(),
        group: false,
        first: false,
        last: false,
        text: false,
        switch: false,
        on: false,
        opens: false,
    }
}

/// Each group's rows share one card: its first and last row round its corners.
fn group_corners(d: &mut [DetailLine]) {
    let n = d.len();
    for i in 0..n {
        let before = i == 0 || d.get(i - 1).is_none_or(|x| x.group);
        let after = d.get(i + 1).is_none_or(|x| x.group);
        if let Some(x) = d.get_mut(i) {
            if !x.group {
                x.first = before;
                x.last = after;
            }
        }
    }
}

/// A look for one person (N1) shown in their conversation and card, or none (`lookup` empty: a group, or someone
/// not in Contacts). `their` is their contact colour.
fn show_look(win: &TalkWindow, u: &Ui, lookup: &str, their: u32) {
    let look = talk_logic::looks::of(&u.k, lookup);
    let shown = look.shown(their, 0);
    let s = shown.unwrap_or_default();
    win.set_look_on(shown.is_some());
    win.set_look_theirs(col(s.theirs));
    win.set_look_theirs_words(col(s.theirs_words));
    win.set_look_has_mine(shown.is_some() && look.mine.is_some());
    win.set_look_mine(col(s.mine));
    win.set_look_mine_words(col(s.mine_words));
    win.set_look_glow(s.glow.is_some());
    win.set_look_glow_colour(col(s.glow.unwrap_or(their)));
    win.set_look_icon(col(s.icon));
    win.set_look_icon_ink(col(plenty_ui::person_look::words_on(s.icon)));
}

/// The contact's page drawn again where it is (after a move), with no new step on Back's trail.
pub(crate) fn open_person_again(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, i: usize) {
    u.going_back = true;
    open_person(win, phone, u, i);
    u.going_back = false;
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
    show_look(win, u, &c.lookup, colour);
    // a family member with no photo here shows the one on their own card (X7)
    let photo = more::photo_of(phone, &c.contact.id)
        .or_else(|| my_card::family_photo(&*u, &c.contact))
        .and_then(|b| more::image_of(&b, 288));
    win.set_person_has_photo(photo.is_some());
    win.set_person_photo(photo.unwrap_or_default());
    // the header card (TD 7): the main number under the name; Call, Text and Email (Email only with an address)
    let first = c.contact.phones.first().map(|p| p.value.clone());
    win.set_person_line(
        first
            .as_deref()
            .map(talk::numbers::format_au)
            .unwrap_or_default()
            .into(),
    );
    // the card's actions (Plenty Core 0.34.7's ContactActions): Call, Text, Email when there's an address, and Share
    let mut acts: Vec<String> = Vec::new();
    if let Some(n) = &first {
        if u.f.calls() {
            acts.push(format!("call:{n}"));
        }
        if u.f.texting() {
            acts.push(format!("text:{n}"));
        }
    }
    if let Some(e) = c.contact.emails.first() {
        acts.push(format!("email:{}", e.value));
    }
    win.set_person_can_call(acts.iter().any(|a| a.starts_with("call:")));
    win.set_person_can_text(acts.iter().any(|a| a.starts_with("text:")));
    win.set_person_has_email(acts.iter().any(|a| a.starts_with("email:")));
    menus::set_person_acts(acts);
    let mut d: Vec<DetailLine> = Vec::new();
    if !c.contact.phones.is_empty() {
        d.push(detail_group("talk_phone_numbers"));
        for p in &c.contact.phones {
            d.push(DetailLine {
                value: talk::numbers::format_au(&p.value).into(),
                kind: talk_logic::edit::phone_word(p.kind, &p.label).into(),
                action: format!("call:{}", p.value).into(),
                text: u.f.texting(),
                ..detail_row()
            });
        }
    }
    if !c.contact.emails.is_empty() {
        d.push(detail_group("talk_emails"));
        for e in &c.contact.emails {
            d.push(DetailLine {
                value: e.value.clone().into(),
                kind: talk_logic::edit::place_word(e.kind, &e.label).into(),
                action: format!("email:{}", e.value).into(),
                ..detail_row()
            });
        }
    }
    if !c.contact.addresses.is_empty() {
        d.push(detail_group("talk_addresses"));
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
            let words = if parts.is_empty() {
                a.value.clone()
            } else {
                parts.join(", ")
            };
            // tap for the map
            d.push(DetailLine {
                action: format!("map:{words}").into(),
                value: words.into(),
                kind: talk_logic::edit::place_word(a.kind, &a.label).into(),
                opens: true,
                ..detail_row()
            });
        }
    }
    if !c.contact.dates.is_empty() {
        d.push(detail_group("talk_dates"));
        // "29 August", labelled Birthday or Anniversary (0.24.7: Declan's 9a showed a birthday as "--08-29")
        let chosen = talk_logic::pages::shared(&u.k).region;
        let month_first = talk_logic::edit::month_first(&chosen, &phone.country_code());
        let now = phone.now();
        for x in &c.contact.dates {
            // how far off, or how many years (T25): "Birthday · in 8 months", "Anniversary · 11 years"
            let kind = talk_logic::edit::date_type(x.kind, &x.label);
            let far = talk_logic::birthdays::how_far(
                &x.value,
                x.kind == talk::records::event_type::ANNIVERSARY,
                now,
                phone.offset(now),
            );
            d.push(DetailLine {
                value: talk_logic::edit::date_words(&x.value, month_first).into(),
                kind: match far {
                    Some(f) => format!("{kind} · {f}"),
                    None => kind,
                }
                .into(),
                ..detail_row()
            });
        }
    }
    // Gift ideas (T25, on): private to this phone
    if u.k.on(talk_logic::gifts::ON) {
        let n = talk_logic::gifts::of(&u.k, &c.lookup)
            .iter()
            .filter(|g| g.given.is_none())
            .count();
        d.push(detail_group("talk_gift_ideas"));
        d.push(DetailLine {
            value: w("talk_gift_ideas").into(),
            kind: if n == 0 {
                SharedString::new()
            } else {
                n.to_string().into()
            },
            action: format!("gifts:{}", c.lookup).into(),
            ..detail_row()
        });
    }
    if !c.contact.company.is_empty() || !c.contact.job.is_empty() {
        d.push(detail_group("talk_work"));
        d.push(DetailLine {
            value: [c.contact.company.as_str(), c.contact.job.as_str()]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(", ")
                .into(),
            ..detail_row()
        });
    }
    if !c.contact.notes.is_empty() {
        d.push(detail_group("talk_notes"));
        d.push(DetailLine {
            value: c.contact.notes.clone().into(),
            ..detail_row()
        });
    }
    let groups: Vec<&String> = c
        .contact
        .groups
        .iter()
        .filter(|g| !g.trim().eq_ignore_ascii_case(talk_logic::people::EMERGENCY))
        .collect();
    if !groups.is_empty() {
        d.push(detail_group("talk_groups"));
        for g in groups {
            d.push(DetailLine {
                value: g.clone().into(),
                action: format!("group:{g}").into(),
                opens: true,
                ..detail_row()
            });
        }
    }
    // Calls and texts: the last three calls, then See all (their timeline)
    if u.f.calls() || u.f.texting() {
        d.push(detail_group("talk_calls_and_texts"));
        let now = phone.now();
        let mut recent: Vec<(usize, &talk::calls::Row)> = u
            .lines
            .iter()
            .enumerate()
            .flat_map(|(at, g)| g.calls.iter().map(move |call| (at, call)))
            .filter(|(_, call)| {
                c.contact
                    .phones
                    .iter()
                    .any(|p| talk::numbers::same(&p.value, &call.number))
            })
            .collect();
        recent.sort_by_key(|(_, call)| std::cmp::Reverse(call.start));
        for (at, call) in recent.into_iter().take(3) {
            let off = phone.offset(call.start);
            d.push(DetailLine {
                value: w(talk_logic::lists::call_kind_word(call.kind)).into(),
                kind: format!(
                    "{} {}",
                    day_label(call.start, now, off),
                    time_label(call.start, off)
                )
                .into(),
                action: format!("line:{at}").into(),
                opens: true,
                ..detail_row()
            });
        }
        d.push(DetailLine {
            value: w("talk_see_all").into(),
            action: "timeline".into(),
            opens: true,
            ..detail_row()
        });
    }
    // their own card (X7, 0.25.6): what a family member shares on their My card, beside what you keep for them
    if let (Some(st), Some(pc)) = (u.k.store.as_ref(), u.contacts.get(i)) {
        let cards = talk_logic::my_card::family_cards(st, &talk_logic::sync::person(&u.k));
        if let Some(fc) = talk_logic::my_card::card_for(&cards, &pc.contact) {
            let have = |n: &str| {
                pc.contact
                    .phones
                    .iter()
                    .any(|p| talk::numbers::same(&p.value, n))
            };
            let phones: Vec<&String> = fc.phones.iter().filter(|n| !have(n.as_str())).collect();
            let emails: Vec<&String> = fc
                .emails
                .iter()
                .filter(|e| {
                    !pc.contact
                        .emails
                        .iter()
                        .any(|x| x.value.eq_ignore_ascii_case(e.as_str()))
                })
                .collect();
            d.push(DetailLine {
                label: fill("talk_my_card_from_theirs", &[fc.name.as_str()]).into(),
                ..detail_group("talk_my_card_from_theirs")
            });
            if phones.is_empty() && emails.is_empty() {
                d.push(DetailLine {
                    value: w("talk_my_card_from_same").into(),
                    ..detail_row()
                });
            }
            for n in phones {
                d.push(DetailLine {
                    value: talk::numbers::format_au(n).into(),
                    kind: w("talk_my_card_from_them").into(),
                    action: format!("call:{n}").into(),
                    text: u.f.texting(),
                    ..detail_row()
                });
            }
            for e in emails {
                d.push(DetailLine {
                    value: e.clone().into(),
                    kind: w("talk_my_card_from_them").into(),
                    action: format!("email:{e}").into(),
                    ..detail_row()
                });
            }
        }
    }
    // For this person: each number's SIM, ringtone, message sound, Emergency contact
    d.push(detail_group("talk_for_this_person"));
    d.extend(people::contact_lines(phone, u, i));
    // Storage (0.25.8): where it's kept, at the very bottom, with its Move button
    d.extend(storage::rows(phone, u, i));
    group_corners(&mut d);
    win.set_details(model(d));
    // where Back goes: the trail, or where a new trail was opened from
    if arrive(win, u, &nav::Step::Person(i)) {
        u.before_sub = win.get_screen();
    }
    u.person = Some(i);
    mark_beside(win);
    win.set_screen(screen::CONTACT);
}

/// The page in front, when it's one the trail keeps (a conversation, a contact's page or a list).
fn here_step(win: &TalkWindow, u: &Ui) -> Option<nav::Step> {
    match win.get_screen() {
        screen::CONVERSATION => u.thread.clone().map(nav::Step::Conversation),
        screen::CONTACT => u.person.map(nav::Step::Person),
        screen::LIST => Some(lists::here(u)),
        _ => None,
    }
}

/// [`nav::arrive`] for the page in front as `to` opens; nothing changes while Back opens a page from the trail.
/// True when a new trail starts.
pub(crate) fn arrive(win: &TalkWindow, u: &mut Ui, to: &nav::Step) -> bool {
    if std::mem::take(&mut u.going_back) {
        return false;
    }
    let from = here_step(win, u);
    nav::arrive(&mut u.trail, from, to)
}

/// Back from a conversation, a contact's page or a list: the page before it on the trail, opened as it was. False
/// when the trail is empty (Back goes where the first page was opened from).
pub(crate) fn back_on_trail(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) -> bool {
    let Some(step) = nav::back(&mut u.trail) else {
        return false;
    };
    u.going_back = true;
    match step {
        nav::Step::Conversation(c) => open_conversation(win, phone, u, c),
        nav::Step::Person(i) => open_person(win, phone, u, i),
        nav::Step::List(kind, about) => lists::open_again(win, phone, u, &kind, &about),
    }
    u.going_back = false;
    true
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
            leave_for_call(win, u);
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
    lock_for_call(win, u, on_call_screen);
    if u.over_lock != on_call_screen {
        u.over_lock = on_call_screen;
        phone.over_lock(on_call_screen);
        phone.call_screen_shown(on_call_screen);
    }
}

/// App lock never covers the call screen, so a call can always be answered (Plenty Core 0.34.9's `lock::hold`): held
/// off while the call screen is up. A lock already up when a call comes steps aside for it and is up again as the
/// call screen closes, before anything else shows.
fn lock_for_call(win: &TalkWindow, u: &mut Ui, on: bool) {
    plenty_ui::lock::hold(on);
    if on {
        if lock_showing(win) {
            u.lock_under_call = true;
            win.global::<PlentyLockHost>().set_open(false);
        }
    } else if std::mem::take(&mut u.lock_under_call) {
        let lock = talk_logic::pages::lock(&u.k);
        if lock.on {
            open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
        }
    }
}

/// Speaker on the call screen or the call bar (DB-01). The first time a Bluetooth device is there and Android would
/// still ask, Nearby devices is asked for first, through Plenty Core's permission flow, so the chooser can name each
/// device; the chooser opens once it's answered. A "no" still opens it, each device as "Bluetooth" without its name,
/// and it isn't asked again here: Settings › Permissions › Nearby devices asks whenever the person wants.
fn speaker_pressed(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let now = phone.calls_now();
    let ask = now.routes.iter().any(|r| r == "bluetooth")
        && phone.need_state(Need::NearbyDevices) == NeedState::CanAsk
        && !u.k.on(talk::settings::NEARBY_ASKED);
    if !ask {
        sound_chooser(win, phone);
        return;
    }
    u.k.set(
        talk::settings::MAIN,
        talk::settings::NEARBY_ASKED,
        serde_json::json!(true),
    );
    let _ = u.k.save();
    phone.fix_need(
        Need::NearbyDevices,
        Box::new(|_allowed| {
            let _ = slint::invoke_from_event_loop(|| {
                more::with_app(|w, p, _s| {
                    // the call may have ended while Android asked
                    if !p.calls_now().calls.is_empty() {
                        sound_chooser(w, p);
                    }
                });
            });
        }),
    );
}

/// The sound chooser (DB-01, Plenty Core 0.34.1's quick chooser): Phone and Speaker, each Bluetooth device by its
/// own name, a wired headset when one's in; the one in use ticked. A tap moves the sound at once. Without Nearby
/// devices Android gives no names: one device is just "Bluetooth", and two or more are "Device 1", "Device 2" under it.
fn sound_chooser(win: &TalkWindow, phone: &dyn AppPhone) {
    let now = phone.calls_now();
    let mut choices =
        plenty_ui::people::sound_choices(&now.routes, &now.device_names(), &now.route, &now.device);
    if choices.is_empty() {
        return;
    }
    let nameless: Vec<usize> = choices
        .iter()
        .enumerate()
        .filter(|(_, c)| c.route.starts_with("bluetooth:") && c.line.trim().is_empty())
        .map(|(i, _)| i)
        .collect();
    if nameless.len() > 1 {
        for (n, i) in nameless.into_iter().enumerate() {
            if let Some(c) = choices.get_mut(i) {
                c.line = fill("talk_bluetooth_device", &[(n + 1).to_string().as_str()]);
            }
        }
    }
    let items: Vec<MenuItem> = choices
        .iter()
        .map(|c| MenuItem {
            title: c.title.clone().into(),
            line: c.line.clone().into(),
            ticked: c.chosen,
            danger: false,
        })
        .collect();
    let icons: Vec<slint::Image> = choices.iter().map(|c| icon(c.icon)).collect();
    let routes: Vec<String> = choices.into_iter().map(|c| c.route).collect();
    open_quick(
        win,
        plenty_ui::people::sound_title(),
        items,
        icons,
        move |picked| {
            let Some(r) = picked.and_then(|i| routes.get(i).cloned()) else {
                return;
            };
            more::with_app(|_w, p, _s| p.route(&r));
        },
    );
}

/// The SIM chooser for a call waiting for its SIM (Fossify's): each SIM by its name; a tap places the call with it,
/// and closing the chooser without one ends the call, which would otherwise wait at "Calling…".
fn sim_chooser(win: &TalkWindow, phone: &dyn AppPhone, call: &str) {
    let sims = phone.sims();
    if sims.is_empty() {
        return;
    }
    let items: Vec<MenuItem> = sims
        .iter()
        .map(|(_, label)| MenuItem {
            title: label.clone().into(),
            line: SharedString::new(),
            ticked: false,
            danger: false,
        })
        .collect();
    let icons: Vec<slint::Image> = sims.iter().map(|_| icon("call")).collect();
    let ids: Vec<String> = sims.into_iter().map(|(id, _)| id).collect();
    let call = call.to_string();
    open_quick(win, &w("talk_choose_sim"), items, icons, move |picked| {
        more::with_app(|_w, p, _s| match picked.and_then(|i| ids.get(i)) {
            Some(sim) => {
                if !p.act(&call, "sim", sim) {
                    p.log("calls: the SIM couldn't be chosen");
                }
            }
            None => {
                let _ = p.act(&call, "end", "");
            }
        });
    });
}

fn refresh_call_state(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let now = phone.calls_now();
    let calls = talk_logic::answers::bar_calls(&now, &|n: &str| u.name_for(n));
    // a call waiting for its SIM ("ask every time" with two SIMs; Plenty Core 0.34.5): the SIMs, once a call
    match now.calls.iter().find(|c| c.state == "choose_sim") {
        Some(c) if u.sim_asked.as_deref() != Some(c.id.as_str()) => {
            u.sim_asked = Some(c.id.clone());
            sim_chooser(win, phone, &c.id);
        }
        Some(_) => {}
        None => u.sim_asked = None,
    }
    match callbar::show(&calls, phone.now()) {
        Show::Nothing => {
            win.set_call_pad(false);
            win.set_bar_shown(false);
            u.ringing_shown = None;
            if win.get_screen() == screen::CALL {
                let to = back_from_call(u);
                if to == screen::TABS {
                    show_tab(win, phone, u);
                }
                win.set_screen(to);
                // opened for the call: the person goes back to what they were doing before it rang
                if std::mem::take(&mut u.call_opened_app) {
                    phone.step_back();
                }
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
            // their look's colour on their call screen (N1); Answer and End call keep theirs
            let look = u.contact_for(&number).and_then(|pc| {
                let look = talk_logic::looks::of(&u.k, &pc.lookup);
                look.shown(u.colour_of(pc), 0)
            });
            let (colour, ink) = match look {
                Some(s) => (col(s.theirs), col(s.theirs_words)),
                None => (colour, ink),
            };
            win.set_call_ringing(true);
            win.set_call_pad(false);
            // Silence (a second call too, DB-05): the screen stays up and says so
            win.set_call_top(if c.is_some_and(|c| c.silenced) {
                plenty_ui::people::ringing_silenced().into()
            } else {
                w("talk_incoming_call").into()
            });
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
                    // rang while the app was in front: it stays when the call ends
                    u.before_call = win.get_screen();
                    u.call_opened_app = false;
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
            win.set_bar_speaker(plenty_ui::people::sound_away(&now.route));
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
            // the band: the person's picture and their short name (DB-02)
            let (initial, colour, ink) = person_line(u, &number, &shown);
            win.set_bar_initial(initial.into());
            win.set_bar_colour(colour);
            win.set_bar_ink(ink);
            win.set_bar_title(u.short_for(&number).unwrap_or(shown).into());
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
            let mut keys: Vec<CallKey> = buttons
                .iter()
                .map(|x| CallKey {
                    icon: icon(x.icon),
                    label: w(x.word).into(),
                    on: x.on,
                    enabled: x.enabled,
                })
                .collect();
            // Saved phone menus (T13, 0.25.6, off): once the call is answered, one key presses the saved keys
            let answered = now
                .calls
                .iter()
                .any(|c| c.id == b.call && c.state == "active");
            if let Some(m) = talk_logic::phone_menus::for_number(&u.k, &number).filter(|_| answered)
            {
                u.call_keys.push("phone_menu");
                keys.push(CallKey {
                    icon: icon("dialpad"),
                    label: talk_logic::phone_menus::key_label(&m).into(),
                    on: false,
                    enabled: true,
                });
            }
            win.set_call_keys(model(keys));
        }
    }
}

/// Presses a saved phone menu's keys on the call (T13): a short tone each, a comma waits 2 seconds. Only from a tap.
fn press_menu(u: &Ui) {
    let number = u
        .phone
        .calls_now()
        .calls
        .iter()
        .find(|c| c.id == u.call_main)
        .map(|c| c.number.clone())
        .unwrap_or_default();
    let Some(m) = talk_logic::phone_menus::for_number(&u.k, &number) else {
        return;
    };
    let mut at = 0u64;
    for s in talk_logic::phone_menus::steps(&m.keys) {
        match s {
            talk_logic::phone_menus::Step::Wait => at += talk_logic::phone_menus::WAIT_MS,
            talk_logic::phone_menus::Step::Key(c) => {
                let down = u.phone.clone();
                slint::Timer::single_shot(std::time::Duration::from_millis(at), move || {
                    down.act("", "keydown", &c.to_string());
                });
                let up = u.phone.clone();
                slint::Timer::single_shot(std::time::Duration::from_millis(at + 180), move || {
                    up.act("", "keyup", "");
                });
                at += 400;
            }
        }
    }
}

fn show_settings(win: &TalkWindow, u: &mut Ui) {
    // Ring a phone and I'm OK (TALK-03): what the background took in since
    u.k.reread(talk_logic::ring::FILE);
    let page = match u.settings_stack.last() {
        Some(id) => talk_logic::pages::page(u.f, &u.k, id)
            .or_else(|| (id == plenty_ui::reach::PAGE).then(|| reach::page(u)))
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
            })
            .or_else(|| {
                (id == talk_logic::pages::ids::HISTORY).then(|| {
                    let now = u.phone.now();
                    let offset = u.phone.offset(now) / 60_000;
                    talk_logic::pages::change_history(&u.k, now, offset)
                })
            })
            .or_else(|| {
                (id == talk_logic::ring::PAGE && household::shown(u)).then(|| {
                    let phone = u.phone.as_ref();
                    let when = |at: i64| lists::when_words(phone, at);
                    talk_logic::ring::page(&u.k, phone.now(), &when)
                })
            }),
        None => Some(talk_logic::pages::main(u.f)),
    };
    let Some(mut p) = page else {
        u.settings_stack.pop();
        return;
    };
    // Lock the data on this phone, in Privacy and security (Plenty Core 0.35.0, C4; 0.25.3)
    talk_logic::pages::add_data_lock(&mut p, u.f, &u.k, u.phone.joined());
    talk_logic::pages::shorten_simple_moves(&mut p, u.f);
    talk_logic::pages::add_change_history(&mut p);
    talk_logic::ring::add_to_main(&mut p, household::shown(u), &u.k);
    // calls over the lock screen, when Android has it off (Plenty Core 0.34.5)
    let p = if p.id == plenty_ui::settings::ids::NOTIFICATIONS {
        talk_logic::pages::with_full_screen_row(p, u.f, u.phone.full_screen_allowed())
    } else {
        p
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
    // Lock the data on this phone is found by search too
    let joined = u.phone.joined();
    for p in &mut pages {
        talk_logic::pages::add_data_lock(p, u.f, &u.k, joined);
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
    let now = u.phone.now();
    let offset = u.phone.offset(now) / 60_000;
    pages.push(talk_logic::pages::change_history(&u.k, now, offset));
    let shown = household::shown(u);
    if shown {
        let phone = u.phone.as_ref();
        let when = |at: i64| lists::when_words(phone, at);
        pages.push(talk_logic::ring::page(&u.k, now, &when));
    }
    for p in &mut pages {
        talk_logic::pages::shorten_simple_moves(p, u.f);
        talk_logic::pages::add_change_history(p);
        talk_logic::ring::add_to_main(p, shown, &u.k);
    }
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
        u.phone.joined(),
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

/// Settings › Permissions' row for Nearby devices (Talk and Phone: each Bluetooth device's name in the sound chooser).
const NEARBY_ROW: &str = "nearby_devices";

/// Settings › Permissions: each thing the app may ask for, Allowed or Not allowed, then Android's own page.
fn permissions_page(f: Flavour, phone: &dyn AppPhone) -> plenty_ui::settings::Page {
    let mut list: Vec<plenty_ui::settings::Need> = needs(f)
        .into_iter()
        .map(|(id, title, why, perms)| plenty_ui::settings::Need {
            id,
            title,
            why,
            allowed: perms.iter().all(|p| phone.has_permission(p)),
        })
        .collect();
    if f.calls() {
        let state = phone.need_state(Need::NearbyDevices);
        if state != NeedState::NotOnThisPhone {
            list.push(plenty_ui::settings::Need {
                id: NEARBY_ROW,
                title: w("plenty_perm_nearby"),
                why: w("talk_perm_nearby_why"),
                allowed: state == NeedState::Granted,
            });
        }
    }
    plenty_ui::settings::permissions(&list, Vec::new())
}

/// A Permissions row tapped: Android's question when it isn't allowed, else the app's page in Android's settings.
/// False when it isn't one.
pub(crate) fn permission_tapped(f: Flavour, phone: &dyn AppPhone, id: &str) -> bool {
    if id == NEARBY_ROW && f.calls() {
        // Android's question, or (refused twice) the closest switch, watched; once allowed, Android's own page for
        // it; the page shows the answer
        phone.open_or_ask_need(
            Need::NearbyDevices,
            Box::new(|_allowed| {
                let _ = slint::invoke_from_event_loop(|| {
                    more::with_app(|w, _p, s| {
                        if w.get_screen() == screen::SETTINGS {
                            show_settings(w, s);
                        }
                    });
                });
            }),
        );
        return true;
    }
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
    // never a word alone on a button's last line (Plenty Core 0.34.8: "Join Plenty Connect" at large text)
    let lone = plenty_ui::words::no_lone_word;
    win.set_fo_main(lone(&w("plenty_welcome_backup_no")).into());
    win.set_fo_second(lone(&w("plenty_welcome_backup_yes")).into());
    win.set_fo_third(lone(&w("plenty_core_join_connect")).into());
    win.set_fo_link(w("plenty_core_privacy_link").into());
}

fn default_step_words(win: &TalkWindow, f: Flavour) {
    let (title, go) = match f {
        Flavour::Talk => ("talk_default_title_both", "talk_default_go_both"),
        Flavour::Phone => ("talk_default_title_phone", "talk_default_go_phone"),
        _ => ("talk_default_title_texts", "talk_default_go_texts"),
    };
    // never a word alone on a line (Plenty Core 0.34.8: "Use Messages for texts" left "texts" alone at large text)
    let lone = plenty_ui::words::no_lone_word;
    win.set_fo_title(lone(&w(title)).into());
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
    win.set_fo_main(lone(&w(go)).into());
    win.set_fo_second(lone(&w("talk_not_now")).into());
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
    let lone = plenty_ui::words::no_lone_word;
    win.set_fo_main(lone(&w("talk_open_default_apps")).into());
    win.set_fo_second(w("talk_not_now").into());
    win.set_fo_third(SharedString::new());
    win.set_fo_link(SharedString::new());
}

fn needs_roles(phone: &dyn AppPhone, f: Flavour) -> bool {
    (f.calls() && !phone.holds(Role::Dialer)) || (f.texting() && !phone.holds(Role::Sms))
}

/// The default-app step before a join from first open: the phone role, then the texting role (each asked once, as
/// the app comes back from the one before), then the join.
fn join_roles_next(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let f = u.f;
    if u.more.join_after_roles < 2 && f.calls() && !phone.holds(Role::Dialer) {
        u.more.join_after_roles = 2;
        phone.ask_role(Role::Dialer);
        return;
    }
    if u.more.join_after_roles < 3 && f.texting() && !phone.holds(Role::Sms) {
        u.more.join_after_roles = 3;
        phone.ask_role(Role::Sms);
        return;
    }
    u.more.join_after_roles = 0;
    phone.log("first open: roles asked, the join next");
    win.set_screen(screen::FIRST);
    open_join(win, phone, u);
}

/// The default-app step's roles one after another without a join: the phone role, then the texting role as the
/// app comes back from the first (Android shows one role's question at a time). False when none is left to ask.
fn roles_next(phone: &dyn AppPhone, u: &mut Ui) -> bool {
    let f = u.f;
    if u.more.roles_asking < 2 && f.calls() && !phone.holds(Role::Dialer) {
        u.more.roles_asking = 2;
        phone.ask_role(Role::Dialer);
        return true;
    }
    if u.more.roles_asking < 3 && f.texting() && !phone.holds(Role::Sms) {
        u.more.roles_asking = 3;
        phone.ask_role(Role::Sms);
        return true;
    }
    u.more.roles_asking = 0;
    false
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

/// The tabs drawn at once from what's known, and the lists read again off the screen's thread (they redraw when
/// they arrive).
fn reload(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    show_tab(win, phone, u);
    load_later(phone, u);
}

fn save(phone: &dyn AppPhone, u: &mut Ui) {
    if u.k.save().is_err() {
        phone.log("kept: couldn't save");
    }
    share_extras(phone);
    // a birthday setting may have changed (X12): planned again only when the plan does
    birthdays::replan(phone, u);
}

/// TALK-05: colours and call notes in step with the other three apps (and, through the one holding the family store,
/// every device); what came in is read again and drawn.
fn share_extras(phone: &dyn AppPhone) {
    phone.share_extras(Box::new(|taken| {
        if taken == 0 {
            return;
        }
        let _ = slint::invoke_from_event_loop(|| {
            more::with_app(|w, p, s| {
                let dir = p.files().unwrap_or_else(std::env::temp_dir).join("talk");
                s.k = Kept::load(&dir);
                s.colours = s.k.colours();
                if w.get_screen() == screen::TABS {
                    draw_tab(w, p, s);
                }
            });
        });
    }));
}

/// 0.24.6: what came from Plenty Connect (or a backup) and couldn't be written into Android's stores yet is written
/// once the phone allows it (at start, and each time the app comes back from Android's question or its settings);
/// the lists are read again when anything went in.
fn write_waiting(phone: &dyn AppPhone) {
    phone.write_waiting(Box::new(|written| {
        if written == 0 {
            return;
        }
        let _ = slint::invoke_from_event_loop(|| {
            more::with_app(|w, p, s| {
                let dir = p.files().unwrap_or_else(std::env::temp_dir).join("talk");
                s.k = Kept::load(&dir);
                if w.get_screen() == screen::TABS {
                    s.loads.quiet = true;
                    load_later(p, s);
                }
            });
        });
    }));
}

// ---------------------------------------------------------------- Plenty Connect's join screen

/// The join screen for a link, the person it was made for and where the join is.
fn show_join(
    win: &TalkWindow,
    link: &plenty_sync::link::JoinLink,
    person: Option<&str>,
    state: &plenty_ui::join::State,
) {
    show_join_waiting(win, link, person, state, None);
}

/// The join screen, and once joined what's waiting to go into the phone (the Restore check found the join's words
/// never said so, 25 Dec: the link's join used this screen, not the join runner's Got it page).
fn show_join_waiting(
    win: &TalkWindow,
    link: &plenty_sync::link::JoinLink,
    person: Option<&str>,
    state: &plenty_ui::join::State,
    waiting: Option<&str>,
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
    let status = match waiting.filter(|t| !t.trim().is_empty()) {
        Some(t) if matches!(state, plenty_ui::join::State::Joined { .. }) => {
            format!("{}\n\n{t}", v.status)
        }
        _ => v.status,
    };
    win.set_j_status(status.into());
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

/// The join's Getting page says how far the first round has got (Plenty Core 0.34.7's "N of M": "Getting your things
/// from Home… 1,240 of 5,120 brought in"), from the round's thread; only while the page shows Getting.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn join_getting(line: String) {
    // a round in the background with no screen (Android's job, another app's door) has no page to tell
    if !SCREEN_UP.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let _ = slint::invoke_from_event_loop(move || {
        more::with_app(|win, _phone, _u| {
            let shown = plenty_join_with(|f| f.progress(&line));
            if shown == Some(plenty_ui::join_start::Effect::Show) {
                plenty_join_show(win);
            }
        });
    });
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
                    let (state, waiting) = match result {
                        Ok((house, waiting)) => (plenty_ui::join::State::Joined { house }, waiting),
                        Err(e) if e.is_empty() => (
                            plenty_ui::join::State::Failed(w("plenty_connect_failed")),
                            None,
                        ),
                        Err(e) => (plenty_ui::join::State::Failed(e), None),
                    };
                    show_join_waiting(&win, &shown, None, &state, waiting.as_deref());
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
        // joined after using the app a while (0.25.8): "Move all your contacts to Plenty Connect?", Yes first
        if phone.joined() {
            storage::ask_after_join(win, phone, u);
        }
        return;
    }
    u.k.opened = true;
    save(phone, u);
    // the step came before the join already (0.24.6): not again
    if !u.k.asked_default && needs_roles(phone, u.f) {
        default_step_words(win, u.f);
        win.set_screen(screen::DEFAULT);
    } else {
        reload(win, phone, u);
        win.set_screen(screen::TABS);
    }
}

/// Lock the data on this phone's switch (0.25.3): on at once; off asks first (Cancel is the safe choice), then the
/// data is opened back to plain off the screen's thread. The choice is this phone's own.
fn data_lock_toggled(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, on: bool) {
    if on {
        keep_data_lock(phone, u, true);
        show_settings(win, u);
        return;
    }
    let (title, body, off) = plenty_ui::data_lock::turn_off_question(u.f.short_name());
    open_confirm(win, &title, &body, &off, &w("cancel"), true, move |yes| {
        more::with_app(|w, p, u| {
            if yes {
                keep_data_lock(p, u, false);
            }
            show_settings(w, u);
        });
    });
}

/// Keeps the data lock's choice and seals or opens the data to match.
fn keep_data_lock(phone: &dyn AppPhone, u: &mut Ui, on: bool) {
    let key = plenty_ui::data_lock::KEY;
    u.k.set(talk::settings::MAIN, key, serde_json::json!(on));
    save(phone, u);
    phone.apply_data_lock();
}

/// A sync clash, side by side, over everything (0.25.2): Core's words, this phone's version chosen to start.
pub(crate) fn open_clash(
    win: &TalkWindow,
    explain: &str,
    mine: plenty_ui::clash::Side,
    theirs: plenty_ui::clash::Side,
) {
    let side = |s: plenty_ui::clash::Side| ClashSide {
        who: s.who.into(),
        lines: model(
            s.lines
                .into_iter()
                .map(|l| ClashLine {
                    label: l.label.into(),
                    value: l.value.into(),
                    changed: l.changed,
                })
                .collect(),
        ),
    };
    win.set_clash_title(w("plenty_core_clash_title").into());
    win.set_clash_explain(explain.into());
    win.set_clash_mine(side(mine));
    win.set_clash_theirs(side(theirs));
    win.set_clash_chosen(0);
    win.set_clash_chosen_label(w("plenty_core_clash_this_one").into());
    win.set_clash_after(w("plenty_core_clash_after").into());
    win.set_clash_keep_label(plenty_ui::clash::keep_label(0).into());
    win.set_clash_both_label(w("plenty_core_clash_keep_both").into());
    win.set_clash_open(true);
}

/// The page the call screen goes back to is remembered (never the call screen itself).
fn leave_for_call(win: &TalkWindow, u: &mut Ui) {
    let here = win.get_screen();
    if here != screen::CALL {
        u.before_call = here;
    }
}

/// Where the call screen goes back to: the page the person was on, when it still has what it showed, else the tabs
/// (0.24.7, Declan's 9a: a call silenced and rung out left a blank contact page, as any screen past a contact's
/// page, the call screen itself included, was taken for one). Never an empty page.
fn back_from_call(u: &Ui) -> i32 {
    let s = u.before_call;
    let shown = match s {
        screen::CONVERSATION => u.thread.is_some(),
        screen::CONTACT => u.person.is_some(),
        screen::DIALPAD | screen::SETTINGS | screen::LIST => true,
        _ => false,
    };
    if shown {
        s
    } else {
        screen::TABS
    }
}

/// Where the app was asked to open, on start or while it was open (Android's new intent): `call` (the call
/// notification), `calls` (the missed-call notification), `dial:<number>` (a `tel:` link: the dialpad with the
/// number, as 0.20.4's), `text:<number>` and a new line and words (an `sms:`/`smsto:` link or a new text's
/// notification: that conversation, the words in its box), `share:<words>` (words shared to the app: a new text
/// with them), `share_picture:<address>` (a picture shared to the app: a new picture message), or a join link.
pub(crate) fn go_to(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, place: &str) {
    // a household question's notification (TALK-03): "Sam asks: are you OK?" over where the app was
    if let Some(id) = place.strip_prefix(talk_logic::ring::OPEN_ASK) {
        household::ask(win, phone, u, id);
        return;
    }
    // the "I'm OK" check's reminder (X13): Android opened Talk once the phone was unlocked; answered here, on its page
    if place == talk_logic::ok_check::OPEN {
        if household::shown(u) {
            u.settings_stack = vec![talk_logic::ring::PAGE.to_string()];
            show_settings(win, u);
        }
        household::ok_now(win, phone, u);
        return;
    }
    if place == "call" {
        leave_for_call(win, u);
        refresh_calls(win, phone, u);
        // opened for the call (its notice): the app steps back once it ends
        u.call_opened_app = true;
        win.set_screen(screen::CALL);
    } else if place == "bin" && phone.package().ends_with(".debug") {
        // Screens' bin steps open it straight away (debug builds only)
        more::open_bin(win, phone, u);
    } else if place == "blocked" && phone.package().ends_with(".debug") {
        // Screens' emergency step opens Blocked numbers straight away (debug builds only)
        lists::open(win, phone, u, talk_logic::lists::kind::BLOCKED, "");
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
    } else if let Some(lookup) = place.strip_prefix(talk_logic::widget::PLACE) {
        // a favourite tapped on the widget (T29): call them, else text them, else their page
        if u.contacts.is_empty() {
            load_contacts(phone, u);
        }
        let Some(i) = u.contacts.iter().position(|c| c.lookup == lookup) else {
            return;
        };
        let number = u
            .contacts
            .get(i)
            .and_then(|c| c.contact.phones.first())
            .map(|p| p.value.clone());
        match number {
            Some(n) if u.f.calls() => call(win, phone, u, &n),
            Some(n) if u.f.texting() => {
                if u.convs.is_empty() {
                    load_conversations(phone, u);
                }
                text_number(win, phone, u, &n);
            }
            _ => open_person(win, phone, u, i),
        }
    } else if place == talk_logic::reach::NEW_TEXT {
        // the New text tile and shortcut (C6, 0.25.6)
        if u.f.texting() {
            if u.convs.is_empty() {
                load_conversations(phone, u);
            }
            lists::open(win, phone, u, talk_logic::lists::kind::NEW_CONVERSATION, "");
        }
    } else if place == talk_logic::reach::SEARCH_CONTACTS {
        // the Search contacts shortcut: the Contacts tab, its search box ready
        if let Some(i) = u.tabs.iter().position(|t| *t == TalkTab::Contacts) {
            win.set_tab(i as i32);
            reload(win, phone, u);
            win.set_screen(screen::TABS);
            win.set_tab_search_focus(win.get_tab_search_focus() + 1);
        }
    } else if let Some(lookup) = place.strip_prefix(talk_logic::reach::CONTACT) {
        // a favourite's shortcut: their page
        if u.contacts.is_empty() {
            load_contacts(phone, u);
        }
        if let Some(i) = u.contacts.iter().position(|c| c.lookup == lookup) {
            open_person(win, phone, u, i);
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

/// Blocks numbers on Android, never an emergency number (TALK-08: the others still are): the words' key for how it
/// went.
pub(crate) fn block_key<S: AsRef<str>>(phone: &dyn AppPhone, numbers: &[S]) -> &'static str {
    let sim = phone.emergency_numbers();
    let (never, rest): (Vec<&str>, Vec<&str>) = numbers
        .iter()
        .map(AsRef::as_ref)
        .partition(|n| talk_logic::emergency::is_emergency(n, &sim));
    let ok = !rest.is_empty() && rest.iter().all(|n| phone.block(n, true));
    if !never.is_empty() {
        "talk_emergency_never_blocked"
    } else if ok {
        "talk_blocked_done"
    } else {
        "talk_blocked_needs_default"
    }
}

/// A text back to a call's number (TALK-05): the first time, Declan is told the text goes to the number shown, which
/// may not be who rang; after that it opens the conversation at once.
pub(crate) fn text_back(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, n: &str) {
    if u.k.on(talk_logic::answers::TEXT_BACK_TOLD) {
        text_number(win, phone, u, n);
        return;
    }
    let number = n.to_string();
    open_confirm(
        win,
        &w("talk_text_back_title"),
        &w("talk_text_back_body"),
        &w("talk_text_back_yes"),
        &w("cancel"),
        false,
        move |yes| {
            if yes {
                crate::more::with_app(|win, phone, u| {
                    u.k.set(
                        talk::settings::MAIN,
                        talk_logic::answers::TEXT_BACK_TOLD,
                        serde_json::Value::Bool(true),
                    );
                    let _ = u.k.save();
                    text_number(win, phone, u, &number);
                });
            }
        },
    );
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

/// A text came in while the app runs (0.24.7, Declan's 9a: Messages stayed as it was, the conversation neither at the
/// top nor unread until the app was opened again): the lists are read again and redrawn where they changed.
pub(crate) fn texts_changed() {
    let _ = slint::invoke_from_event_loop(|| {
        more::with_app(|_w, p, s| {
            s.loads.quiet = true;
            load_later(p, s);
        });
    });
}

/// A sent text's answer or a picture message's download came in (0.25.0): the open conversation is drawn again,
/// so its line ("Sent", "Delivered", "Not sent") and its notices show at once.
pub(crate) fn conversation_changed() {
    let _ = slint::invoke_from_event_loop(|| {
        more::with_app(|w, p, s| {
            if w.get_screen() == screen::CONVERSATION {
                if let Some(t) = s.thread.clone() {
                    open_conversation(w, p, s, t);
                }
            }
        });
    });
}

/// The app came back to the front: a new intent (a link, a notification, a share while it was open) is followed.
pub(crate) fn resumed() {
    more::with_app(|win, phone, u| {
        // another of the four may have changed a colour or a note meanwhile
        share_extras(phone);
        // a permission or role given meanwhile: what waited for it goes in
        write_waiting(phone);
        // Ring a phone and I'm OK (TALK-03): what came meanwhile, and the live channel while the app is open
        household::resumed(win, phone, u);
        // Settings › Plenty Connect open: drawn again, so its card says what's true now (a permission given in
        // Android's settings meanwhile; Plenty Core 0.34.9's comeback rule)
        let page = u.settings_stack.last().map(String::as_str);
        if win.get_screen() == screen::SETTINGS && page == Some(plenty_ui::settings::ids::CONNECT) {
            show_settings(win, u);
        }
        // a role given or taken meanwhile: the tab's "Android needs … set as your phone app" goes or comes at once,
        // not when the lists are read again (0.24.7: it stayed about 5 s after the role was given from Calls, and
        // with the role taken in Android's settings it never came while the lists were unchanged)
        if phone.roles_changed() && win.get_screen() == screen::TABS {
            draw_tab(win, phone, u);
        }
        // back from a role's question asked before a join: the next one, or the join
        if u.more.join_after_roles >= 2 {
            join_roles_next(win, phone, u);
            return;
        }
        // back from the step's first role: the second one, then the lists as usual
        if u.more.roles_asking >= 2 && roles_next(phone, u) {
            return;
        }
        if let Some(Some(place)) = phone.new_opening() {
            if u.k.opened {
                go_to(win, phone, u, &place);
                return;
            }
        }
        // back from Android's question or its settings: a permission may have changed what the lists can show. A
        // start's own load (a moment ago, same permissions) isn't made twice (TF-02: coming back loaded twice).
        if u.k.opened && win.get_screen() == screen::TABS {
            // what's drawn stays drawn (the first frame back is at once); a load redraws only the rows that changed
            timing::mark("back");
            let fresh_enough =
                phone.now() - u.loads.at < 3_000 && u.loads.perms == list_perms(phone);
            if !fresh_enough {
                u.loads.quiet = true;
                // read once the frame back is drawn (on the emulator the read slowed it past the 1 s limit), or in
                // half a second if no frame comes
                timing::load_after_frame();
                slint::Timer::single_shot(std::time::Duration::from_millis(500), || {
                    if timing::take_load_after() {
                        more::with_app(|_win, phone, u| load_later(phone, u));
                    }
                });
            }
        }
    });
}

/// The app's screen is up ([`run`] has started): only then is there an event loop to carry the round's words to.
static SCREEN_UP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Starts the app on its window. `opened`: where it was asked to open (see [`go_to`]).
pub fn run(win: &TalkWindow, phone: Rc<dyn AppPhone>, opened: Option<String>) {
    SCREEN_UP.store(true, std::sync::atomic::Ordering::Relaxed);
    frame::new_window();
    timing::start();
    let started = std::time::Instant::now();
    {
        // each marked moment is logged once the frame after it is drawn (Screens' timing check reads the lines)
        let p = phone.clone();
        let _ = win.window().set_rendering_notifier(move |state, _api| {
            if matches!(state, slint::RenderingState::AfterRendering) {
                if let Some((what, ms)) = timing::drawn() {
                    p.log(&format!("time: {what} {ms} ms"));
                }
                // this window's first frame is up: the waiting start work goes (the sync job, the scheduled texts'
                // alarms), on a warm start too (0.25.3)
                frame::drawn();
                if timing::take_whole_list() {
                    let _ = slint::invoke_from_event_loop(|| {
                        more::with_app(|win, phone, u| {
                            draw_tab(win, phone, u);
                            build_others(win, phone, u, FIRST_PAGE);
                        });
                    });
                } else if timing::take_others() {
                    let _ = slint::invoke_from_event_loop(|| {
                        more::with_app(|win, phone, u| build_others(win, phone, u, usize::MAX));
                    });
                }
                if timing::take_load_after() {
                    let _ = slint::invoke_from_event_loop(|| {
                        more::with_app(|_win, phone, u| load_later(phone, u));
                    });
                }
            }
        });
    }
    let f = Flavour::from_package(&phone.package());
    let (bar, accent) = f.colours();
    let choices = plenty_ui::theme::Choices::default();
    apply_theme(win, &choices, true, bar, accent);
    let dir = phone
        .files()
        .unwrap_or_else(std::env::temp_dir)
        .join("talk");
    phone.data_key_ready();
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
    // what Simple mode moves to Settings, said under Accessibility (Plenty Core 0.35.0, C3)
    let moves = talk_logic::pages::simple_moves(f);
    let named: Vec<&str> = moves.iter().map(String::as_str).collect();
    plenty_ui::accessibility::set_simple_moves(&named);
    let u = Rc::new(RefCell::new(Ui::new(f, k, tabs.clone(), phone.clone())));
    // the person's own look (Make it yours, Accessibility), as 0.20.4 kept it
    apply_look(win, &u.borrow());
    // what new texts' notifications show on a locked phone
    phone.lock_screen(&talk_logic::pages::lock_screen(&u.borrow().k));
    // flip to silence and pocket mode (T15), as the app starts
    phone.apply_ringing_moves();
    win.set_app_name(f.name().into());
    win.set_app_colour(col(bar));
    let logo: &[u8] = match f {
        Flavour::Talk => include_bytes!("../ui/logos/talk.svg"),
        Flavour::Phone => include_bytes!("../ui/logos/phone.svg"),
        Flavour::Messages => include_bytes!("../ui/logos/messages.svg"),
        Flavour::Contacts => include_bytes!("../ui/logos/contacts.svg"),
    };
    win.set_logo(slint::Image::load_from_svg_data(logo).unwrap_or_default());
    // the QR code carries the face's own logo (Plenty Core 0.34.8)
    set_qr_logo(win, logo, f.name());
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
        (TalkWindow::set_w_select_all, "talk_select_all"),
        (TalkWindow::set_w_select_none, "talk_select_none"),
        (TalkWindow::set_w_more_options, "talk_more_options"),
        (TalkWindow::set_w_selected, "talk_selected"),
        (TalkWindow::set_w_call, "talk_call"),
        (TalkWindow::set_w_text, "talk_text"),
        (TalkWindow::set_w_dialpad, "talk_dialpad"),
        (TalkWindow::set_w_dial_hint, "talk_dial_hint"),
        (TalkWindow::set_w_dial_top_hint, "talk_dial_top_hint"),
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
        (TalkWindow::set_w_add_picture, "talk_add_to_message"),
        (TalkWindow::set_w_see_everything, "talk_see_everything"),
        (TalkWindow::set_w_email, "talk_email"),
        (TalkWindow::set_w_more, "talk_more"),
        (TalkWindow::set_w_share, "talk_share"),
        (TalkWindow::set_w_menu, "talk_more_options"),
        (TalkWindow::set_w_search, "talk_search_in_conversation"),
        (TalkWindow::set_w_text_number, "talk_text"),
        (TalkWindow::set_w_nothing_matches, "talk_nothing_matches"),
        (TalkWindow::set_w_scam_line, "talk_scam_card_line"),
        (TalkWindow::set_w_more_replies, "talk_more"),
        (TalkWindow::set_w_not_a_scam, "talk_not_a_scam"),
        (TalkWindow::set_w_clear_search, "plenty_clear_search"),
        (TalkWindow::set_w_react, "talk_react"),
        (TalkWindow::set_w_any_emoji, "talk_any_emoji"),
        (TalkWindow::set_w_pinch_percent, "plenty_core_text_size"),
        (TalkWindow::set_w_play, "talk_play"),
        (TalkWindow::set_w_recording, "talk_recording"),
        (TalkWindow::set_w_rec_cancel, "talk_recording_cancel"),
        (TalkWindow::set_w_rec_send, "talk_recording_send"),
        (TalkWindow::set_w_pause, "talk_pause"),
        (TalkWindow::set_w_words_made_here, "talk_words_made_here"),
        (
            TalkWindow::set_w_turn_into_words,
            "talk_voice_turn_into_words",
        ),
        (TalkWindow::set_w_archive, "talk_archive"),
        (TalkWindow::set_w_delete, "talk_delete"),
    ] {
        set(win, w(key).into());
    }
    // T30: the strip's six, each spoken by its name, and the any-emoji sheet's groups (Plenty Core 0.35.1)
    let spoken: Vec<SharedString> = plenty_ui::emoji::QUICK
        .iter()
        .map(|e| plenty_ui::emoji::name(e).into())
        .collect();
    win.set_react_spoken(model(spoken));
    let groups: Vec<EmojiGroup> = plenty_ui::emoji::Group::ALL
        .iter()
        .map(|g| EmojiGroup {
            glyph: g.glyph().into(),
            name: g.title().into(),
        })
        .collect();
    win.set_emoji_groups(model(groups));
    win.set_w_voicemail(if f.calls() {
        w("talk_voicemail").into()
    } else {
        SharedString::new()
    });
    win.set_w_back_to_app(fill("talk_back_to_app", &[f.short_name()]).into());
    win.set_w_emergency_mark(plenty_ui::people::mark_label().into());
    win.set_w_my_card(w("talk_my_card").into());
    win.set_w_stats_by_week(w("talk_stats_by_week").into());
    win.set_w_send_line(w("talk_send_line").into());
    win.set_w_take_decline(w("talk_take_decline").into());

    // where it starts
    {
        let Ok(mut s) = u.try_borrow_mut() else {
            return;
        };
        if let Some(sizes) = opened.as_deref().and_then(|p| p.strip_prefix(SEED_PLACE)) {
            seed(phone.as_ref(), &mut s, sizes);
        }
        if opened.as_deref() == Some(CONTACTS_LATE_PLACE) && phone.package().ends_with(".debug") {
            CONTACTS_LATE.store(true, std::sync::atomic::Ordering::SeqCst);
            phone.log("test: the contacts come after the messages");
        }
        if !s.k.opened {
            first_open_words(win, f);
            win.set_screen(screen::FIRST);
        } else if !s.k.asked_default && needs_roles(phone.as_ref(), f) {
            default_step_words(win, f);
            win.set_screen(screen::DEFAULT);
        } else {
            // the first frame from what the last load kept, then the lists read again off the screen's thread
            lists_from_cache(phone.as_ref(), &mut s);
            s.loads.quiet = true;
            show_tab(win, phone.as_ref(), &s);
            // the read (its permission checks, its thread) starts once this window's first frame is up
            frame::after(|| {
                let _ = slint::invoke_from_event_loop(|| {
                    more::with_app(|_win, phone, u| {
                        load_later(phone, u);
                        // Lock the data on this phone carried on (or started, once joined), off the screen's thread
                        phone.apply_data_lock();
                    });
                });
            });
            win.set_screen(screen::TABS);
            if s.k.on("open_dial_pad_at_launch") && f.calls() {
                show_dialpad(win, &s);
                win.set_screen(screen::DIALPAD);
            }
        }
        // What's new, once after an update, over the first screen (0.25.2); never on a new install or first open
        if s.k.opened && opened.is_none() {
            news::at_start(win, phone.as_ref(), &mut s);
        }
        if let Some(place) = opened.as_deref() {
            if s.k.opened {
                go_to(win, phone.as_ref(), &mut s, place);
            } else if let Some(link) = place.strip_prefix(JOIN_PLACE) {
                start_join(win, phone.as_ref(), &mut s, link);
            }
        }
        // Ring a phone and I'm OK (TALK-03): the live channel while the app is open
        household::resumed(win, phone.as_ref(), &mut s);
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
        // the screenshot notice (Plenty Core 0.34.7): a screenshot tried while they're blocked says why
        phone.watch_screenshots();
        let p4 = phone.clone();
        let tried = move || p4.screenshot_tried();
        watch_for_screenshots(win, tried, |_w| more::with_app(people::screenshot_tried));
    }

    // 0.24.6: anything waiting to be written into Android's stores, once the first frame is up
    write_waiting(phone.as_ref());
    more::wire(win, phone.clone(), u.clone());
    phone.log(&format!(
        "time: start built {} ms",
        started.elapsed().as_millis()
    ));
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

    // the call screen opening or closing, whichever way it came (a call ringing, its notice, the call bar): App lock
    // is held off while it's up (Plenty Core 0.34.9); the hold is set even when the app's state is busy
    {
        let ww = ww.clone();
        let u = u.clone();
        win.on_call_screen(move |on| {
            plenty_ui::lock::hold(on);
            let (Some(w), Ok(mut s)) = (ww.upgrade(), u.try_borrow_mut()) else {
                return;
            };
            lock_for_call(&w, &mut s, on);
        });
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
                if s.more.join_after_roles != 0 {
                    // the roles one after another (each answered as the app comes back), then the join
                    join_roles_next(&w, p, &mut s);
                    return;
                }
                roles_next(p, &mut s);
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
        // Not now at the step before a join: the join all the same (what comes down waits for the roles)
        if s.more.join_after_roles != 0 {
            s.more.join_after_roles = 0;
            w.set_screen(screen::FIRST);
            open_join(&w, p, &s);
            return;
        }
        reload(&w, p, &mut s);
        w.set_screen(screen::TABS);
    }));
    win.on_fo_third_pressed(with!(|w, p, s| {
        // Join Plenty Connect: the default-app step first when it's needed (24 Dec: a join without the roles brought
        // everything down and wrote nothing), then Plenty Core's one join flow (Back closes it, back here)
        if !s.k.asked_default && needs_roles(p, s.f) {
            s.more.join_after_roles = 1;
            default_step_words(&w, s.f);
            w.set_screen(screen::DEFAULT);
            return;
        }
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
        timing::mark("tab");
        // another tab: choosing ends
        if s.sel.active() {
            s.sel.end();
            w.set_selecting(false);
        }
        w.set_tab(i);
        w.set_search(SharedString::new());
        w.set_chip(0);
        // a tab whose rows are still right keeps them (TF-03)
        draw_tab(&w, p, &s);
    }));
    win.on_searched(with1!(|w, p, s, _t: SharedString| {
        show_tab(&w, p, &s);
    }));
    win.on_chip_chosen(with1!(|w, p, s, i: i32| {
        // Messages' Dates chip asks which days first; until they're picked, All stays
        if w.get_tab_kind() == 1 && i == DATES_CHIP {
            if s.dates.is_none() {
                w.set_chip(0);
            }
            ask_dates(&w, p);
            return;
        }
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
        if w.get_tab_kind() == 2 {
            people::open_tidy(&w, p, &mut s);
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
            // New contact, or Scan a business card or sign (T18)
            2 => card_scan::add_menu(&w),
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
        // choosing several: a tap adds or takes away the row
        if selecting::tapped(&w, p, &mut s, 0, i as usize) {
            return;
        }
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
        // the Call back later rows come first (T9)
        let due = call_later::due_rows(p, &s);
        if let Some((_, number)) = due.get(i as usize) {
            let number = number.clone();
            call_later::call_due(&w, p, &mut s, &number);
            return;
        }
        let i = i - i32::try_from(due.len()).unwrap_or(0);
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
        // choosing several: a tap adds or takes away the row
        if selecting::tapped(&w, p, &mut s, 1, i as usize) {
            return;
        }
        let c = conv_indexes(&s, &w)
            .get(i as usize)
            .and_then(|at| s.convs.get(*at))
            .cloned();
        if let Some(c) = c {
            open_conversation(&w, p, &mut s, c);
        }
    }));
    // T5: a conversation swiped right is archived; Delete, revealed by a swipe left, asks first
    win.on_conversation_swiped(move |i: i32, archive: bool| {
        // run after the swipe's own handler has finished (the list is drawn again)
        let _ = slint::invoke_from_event_loop(move || {
            more::with_app(|w, p, s| {
                let t = conv_indexes(s, w)
                    .get(i as usize)
                    .and_then(|at| s.convs.get(*at))
                    .map(|c| c.thread);
                if let Some(t) = t {
                    let verb = if archive { "archive" } else { "delete_conv" };
                    lists::act(w, p, s, &format!("{verb}:{t}"));
                }
            });
        });
    });
    // a hold on a row: the same choices as its page, in Plenty Core's hold menu
    // a hold on a tab's row starts choosing several (0.24.6, Fossify's way); the row's own menu is on the bar
    win.on_call_held(with1!(|w, p, s, i: i32| {
        selecting::held(&w, p, &mut s, 0, i as usize);
    }));
    win.on_conversation_held(with1!(|w, p, s, i: i32| {
        selecting::held(&w, p, &mut s, 1, i as usize);
    }));
    win.on_contact_held(with1!(|w, p, s, i: i32| {
        selecting::held(&w, p, &mut s, 2, i as usize);
    }));
    win.on_select_close(with!(|w, p, s| {
        selecting::close(&w, p, &mut s);
    }));
    win.on_select_all(with!(|w, p, s| {
        selecting::all(&w, p, &mut s, true);
    }));
    win.on_select_none(with!(|w, p, s| {
        selecting::all(&w, p, &mut s, false);
    }));
    win.on_select_action(with1!(|w, p, s, id: SharedString| {
        selecting::act(&w, p, &mut s, &id, false);
    }));
    win.on_open_archive(with!(|w, p, s| {
        lists::open(&w, p, &mut s, talk_logic::lists::kind::ARCHIVED, "");
    }));
    win.on_my_card_tapped(with!(|w, p, s| {
        my_card::tapped(&w, p, &mut s);
    }));
    // Share on My card's row (0.25.8): shares it straight away, as the menu's Share does
    win.on_my_card_share(with!(|w, p, s| {
        menus::run(&w, p, &mut s, "my_card_share");
    }));
    // the Favourites widget's page (N2, 0.25.6)
    win.on_wl_style_picked(with1!(|w, p, s, i: i32| {
        widget_look::style_picked(&w, p, &mut s, i);
    }));
    win.on_wl_see_through_moved(with1!(|w, p, s, v: f32| {
        widget_look::see_through_moved(&w, p, &mut s, v);
    }));
    win.on_wl_show_toggled(with1!(|w, p, s, on: bool| {
        widget_look::names_toggled(&w, p, &mut s, on);
    }));
    win.on_wl_colours(with!(|w, p, s| {
        let _ = p;
        widget_look::colours(&w, &s);
    }));
    win.on_wl_corners(with!(|w, p, s| {
        let _ = (p, &mut s);
        widget_look::corners(&w);
    }));
    win.on_wl_size(with!(|w, p, s| {
        let _ = (p, &mut s);
        widget_look::size(&w);
    }));
    win.on_wl_add(with!(|w, p, s| {
        let _ = &mut s;
        widget_look::add(&w, p);
    }));
    // Send my settings (C14, 0.25.6)
    win.on_send_group_toggled(with1!(|w, p, s, i: i32| {
        let _ = p;
        send_settings::toggled(&w, &mut s, i as usize);
    }));
    win.on_send_send(with!(|w, p, s| {
        send_settings::send(&w, p, &mut s);
    }));
    win.on_take_group_toggled(with1!(|w, p, s, i: i32| {
        let _ = (p, &mut s);
        send_settings::take_toggled(&w, i as usize);
    }));
    win.on_take_use(with!(|w, p, s| {
        send_settings::take(&w, p, &mut s);
    }));
    win.on_take_decline(with!(|w, p, s| {
        let _ = (p, &mut s);
        send_settings::decline(&w);
    }));
    win.on_contact_tapped(with1!(|w, p, s, i: i32| {
        // choosing several: a tap adds or takes away the row
        if selecting::tapped(&w, p, &mut s, 2, i as usize) {
            return;
        }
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
    // a tap on a pinned person does what the tab is for (0.25.8): Calls calls them, Messages opens their
    // conversation, Contacts opens their card; the hold keeps every other action
    let pin_tap = with1!(|w, p, s, i: i32| {
        let Some((n, lookup)) = s
            .contacts
            .iter()
            .filter(|c| c.contact.starred)
            .nth(i as usize)
            .map(|c| {
                let n = c.contact.phones.first().map(|ph| ph.value.clone());
                (n, c.lookup.clone())
            })
        else {
            return;
        };
        let does = talk_logic::lists::pinned_tap(w.get_tab_kind(), s.f);
        match (does, n) {
            (talk_logic::lists::PinTap::Call, Some(n)) => call(&w, p, &mut s, &n),
            (talk_logic::lists::PinTap::Message, Some(n)) => {
                menus::run(&w, p, &mut s, &format!("text:{n}"));
            }
            _ => menus::run(&w, p, &mut s, &format!("contact:{lookup}")),
        }
    });
    win.on_pinned_tapped(pin_tap);
    // holding a pinned person: Call, Text, Copy number, Open contact, Unpin (TH-02)
    win.on_pinned_held(with1!(|w, p, s, i: i32| {
        let _ = p;
        let idx: Option<usize> = s
            .contacts
            .iter()
            .enumerate()
            .filter(|(_, c)| c.contact.starred)
            .nth(i as usize)
            .map(|(j, _)| j);
        if let Some(j) = idx {
            menus::pinned(&w, &s, j);
        }
    }));
    // the + isn't shown until pinning from it (pick a contact) is built; a person's page pins them
    // the big title's fold, with its two points (0.25.8, the jitter near the top)
    win.on_title_folded(|was, scrolled| talk_logic::lists::title_folded(was, scrolled));
    {
        let phone = phone.clone();
        win.on_tab_fold_changed(move |folded| {
            phone.log(if folded { "fold: folded" } else { "fold: open" });
        });
    }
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
    // a voice message being recorded (C-T1): Send or Delete recording
    win.on_rec_send(|| {
        crate::more::with_app(|w, p, u| record::finish(w, p, u, true));
    });
    win.on_rec_cancel(|| {
        crate::more::with_app(|w, p, u| record::finish(w, p, u, false));
    });
    // a conversation's photos and videos (T2)
    win.on_list_media_tapped(|i| {
        let i = usize::try_from(i).unwrap_or(0);
        crate::more::with_app(|w, p, _u| media::picture_tapped(w, p, i));
    });
    // a voice message (T11)
    win.on_voice_play(|key| {
        crate::more::with_app(|w, p, _u| voice::play(w, p, key));
    });
    win.on_voice_pause(|| {
        crate::more::with_app(|w, p, _u| voice::pause(w, p));
    });
    win.on_voice_seek(|key, f| {
        crate::more::with_app(|w, p, _u| voice::seek(w, p, key, f));
    });
    win.on_voice_nudge(|key, by| {
        crate::more::with_app(|w, p, _u| voice::nudge(w, p, key, by));
    });
    win.on_voice_turn(|key| {
        crate::more::with_app(|w, p, _u| voice::turn(w, p, key));
    });
    win.on_bubble_tapped(with1!(|w, p, s, i: i32| {
        let Some(b) = w.get_bubbles().row_data(i as usize) else {
            return;
        };
        // a scheduled text: Change the time, Send now, Cancel
        if b.scheduled {
            let Some(id) = SCHEDULED_SHOWN.with(|v| {
                usize::try_from(b.key)
                    .ok()
                    .and_then(|i| v.borrow().get(i).copied())
            }) else {
                return;
            };
            let rows = vec![
                menus::MenuChoice::new(
                    &talk_logic::w("talk_scheduled_change_time"),
                    &format!("sched_time:{id}"),
                    false,
                ),
                menus::MenuChoice::new(
                    &talk_logic::w("talk_scheduled_send_now"),
                    &format!("sched_now:{id}"),
                    false,
                ),
                menus::MenuChoice::new(
                    &talk_logic::w("talk_scheduled_cancel"),
                    &format!("sched_cancel:{id}"),
                    true,
                ),
            ];
            menus::menu(&w, &b.text, rows);
            return;
        }
        // a picture message not fetched yet: Download, or Try again after it failed (0.25.0: the tap did nothing
        // when the download couldn't start); the row says "Downloading…" while it's fetched, or why it failed
        if let Some((location, transaction)) = s.mms_waiting.get(&b.key).cloned() {
            s.k.set(
                talk_logic::sent::MMS_FAILED,
                &transaction,
                serde_json::Value::Null,
            );
            if p.fetch_mms(&location, &transaction) {
                s.mms_downloading.insert(b.key);
            } else {
                let why = talk_logic::sent::mms_reason(None);
                s.k.set(
                    talk_logic::sent::MMS_FAILED,
                    &transaction,
                    serde_json::json!(why),
                );
            }
            save(p, &mut s);
            if let Some(t) = s.thread.clone() {
                open_conversation(&w, p, &mut s, t);
            }
            return;
        }
        more::message_actions(&w, &mut s, b.key, b.text.to_string(), !b.mine);
    }));
    // a text that didn't go: sent again (0.25.0, "Not sent · Tap to try again")
    win.on_status_tapped(with1!(|w, p, s, i: i32| {
        let Some(b) = w.get_bubbles().row_data(i as usize) else {
            return;
        };
        let to = s.thread.as_ref().and_then(|t| t.numbers.first().cloned());
        let (Some(to), true) = (to, b.status_failed && b.mine) else {
            return;
        };
        if p.resend_text(i64::from(b.key), &to, &b.text) {
            w.set_undo_label(SharedString::new());
            w.set_message(talk_logic::w("talk_resending").into());
        }
        if let Some(t) = s.thread.clone() {
            open_conversation(&w, p, &mut s, t);
        }
    }));
    win.on_schedule_pressed(with!(|w, p, s| {
        people::schedule_draft(&w, p, &mut s);
    }));
    win.on_send_pressed(with!(|w, p, s| {
        let body = w.get_draft().to_string();
        let Some(c) = s.thread.clone() else {
            return;
        };
        if body.trim().is_empty() {
            return;
        }
        // a group text (T23, 0.25.1): one picture message to everyone in it, so everyone sees the replies (on by
        // default); with that off, a text to each person on their own
        if c.numbers.len() > 1 {
            if s.k.on("send_group_message_mms") {
                more::send_group_text(&w, p, &mut s);
            } else if c.numbers.iter().all(|n| p.send_text(n, &body)) {
                draft_sent(&w, p, &mut s, &c);
                open_conversation(&w, p, &mut s, c);
            }
            return;
        }
        if let Some(to) = c.numbers.first() {
            if p.send_text(to, &body) {
                draft_sent(&w, p, &mut s, &c);
                open_conversation(&w, p, &mut s, c);
            }
        }
    }));
    // each change to the box: kept as the conversation's draft, and the counter near the end of a text (0.25.1)
    win.on_draft_edited(with1!(|w, p, s, text: SharedString| {
        if let Some(c) = s.thread.as_ref() {
            let key = talk_logic::texting::draft_key(c.thread, &c.numbers);
            talk_logic::texting::set_draft(&s.k, &key, &text, p.now());
        }
        let line = if s.k.on("show_character_counter") {
            talk_logic::texting::counter_line(&text)
        } else {
            None
        };
        w.set_draft_counter(line.unwrap_or_default().into());
        // the shortcuts while typing (0.25.8)
        typing::edited(&w, &s, &text);
    }));
    win.on_typing_chip(with1!(|w, p, s, id: SharedString| {
        typing::picked(&w, p, &mut s, &id);
    }));
    // a contact sent in a message (0.25.8): Save to contacts (asks where, as importing does) or Copy its words
    win.on_card_act(|key, what| {
        let bytes = CARDS_SHOWN.with(|c| c.borrow().get(&key).cloned());
        let Some(bytes) = bytes else {
            return;
        };
        crate::more::with_app(|w, p, s| {
            if what.as_str() == "save" {
                more::open_vcard(w, p, s, &bytes);
            } else {
                let people = talk::vcard::read(&String::from_utf8_lossy(&bytes));
                let words: Vec<String> = people
                    .iter()
                    .map(talk_logic::card_share::as_words)
                    .collect();
                p.copy_text(&talk_logic::w("talk_contact_card"), &words.join("\n\n"));
                w.set_undo_label(SharedString::new());
                w.set_message(talk_logic::w("talk_copied").into());
            }
        });
    });
    win.on_conv_not_scam(with!(|w, p, s| {
        let n = s.thread.as_ref().and_then(|t| t.numbers.first().cloned());
        if let Some(n) = n {
            s.k.mark_not_scam(&n, p.now());
            save(p, &mut s);
            w.set_conv_warning(SharedString::new());
            w.set_message(talk_logic::w("talk_scam_cleared").into());
            s.forget_built();
        }
    }));
    win.on_replies_more_pressed(with!(|w, p, s| {
        let _ = (p, &s);
        menus::all_replies(&w);
    }));
    // X11: a suggestion chip under the newest text that came in
    win.on_suggestion_chosen(with1!(|w, p, s, id: SharedString| {
        let offer = CHIPS.with(|t| t.borrow().iter().find(|o| o.id == id.as_str()).cloned());
        if let Some(o) = offer {
            suggestion_chosen(&w, p, &mut s, o.action);
        }
    }));
    // T27: the pinch let go: the app's Text size, as Make it yours sets it
    win.on_pinch_chosen(with1!(|w, p, s, size: f32| {
        let v = plenty_ui::settings::Value::Int(plenty_ui::pinch::font_size_for(size));
        if talk_logic::pages::set_shared(&mut s.k, "font_size", &v) {
            save(p, &mut s);
            apply_look(&w, &s);
        }
    }));
    // T30: a reaction from the strip or the sheet goes into the box, as React's words did, so it's seen before it goes
    win.on_react_picked(with1!(|w, p, s, e: SharedString| {
        let text = REACT_TEXT.with(|t| t.borrow().clone());
        talk_logic::texting::used_emoji(&mut s.k, &e);
        save(p, &mut s);
        w.set_draft(talk_logic::texting::reaction_for(&e, &text).into());
        w.set_undo_label(SharedString::new());
        w.set_message(talk_logic::w("talk_react_note").into());
    }));
    win.on_emoji_changed(with!(|w, p, s| {
        let _ = &p;
        let group = usize::try_from(w.get_emoji_group()).unwrap_or(0);
        let typed = w.get_emoji_search().to_string();
        let recent = talk_logic::texting::recent_emoji(&s.k);
        let (title, shown) = plenty_ui::emoji::for_sheet(group, &typed, &recent);
        w.set_emoji_title(title.into());
        let items: Vec<EmojiItem> = shown
            .into_iter()
            .map(|(glyph, name)| EmojiItem {
                glyph: glyph.into(),
                name: name.into(),
            })
            .collect();
        w.set_emoji_items(model(items));
    }));
    win.on_quick_reply(with1!(|w, p, s, i: i32| {
        let _ = (p, &s);
        if let Some(q) = w.get_quick_replies().iter().nth(i as usize) {
            w.set_draft(q);
        }
    }));
    win.on_conv_more_picked(with1!(|w, p, s, id: SharedString| {
        menus::conversation_picked(&w, p, &mut s, &id);
    }));
    win.on_conv_searched(with1!(|w, p, s, _t: SharedString| {
        if let Some(t) = s.thread.clone() {
            open_conversation(&w, p, &mut s, t);
        }
    }));
    win.on_person_menu(with!(|w, p, s| {
        let _ = p;
        menus::person(&w, &s);
    }));
    // the card's Call, Text, Email and Share (Plenty Core 0.34.7's ContactActions)
    win.on_person_act(with1!(|w, p, s, what: SharedString| {
        if what.as_str() == "share" {
            people::share(&w, &s);
        } else {
            menus::person_act(&w, p, &mut s, what.as_str());
        }
    }));
    // a number's round Text button on a contact's page
    win.on_detail_text(with1!(|w, p, s, i: i32| {
        let a = w
            .get_details()
            .iter()
            .nth(i as usize)
            .map(|d| d.action.to_string())
            .unwrap_or_default();
        if let Some(n) = a.strip_prefix("call:") {
            lists::act(&w, p, &mut s, &format!("text:{n}"));
        }
    }));
    win.on_list_shortcut(with1!(|w, p, s, i: i32| {
        lists::shortcut(&w, p, &mut s, i as usize);
    }));
    win.on_list_menu(with!(|w, p, s| {
        let _ = p;
        lists::menu(&w, &mut s);
    }));
    win.on_conv_call(with!(|w, p, s| {
        let n = s.thread.as_ref().and_then(|t| t.numbers.first().cloned());
        if let Some(n) = n {
            call(&w, p, &mut s, &n);
        }
    }));

    // a contact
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
        } else if let Some(place) = a.strip_prefix("map:") {
            // an address opens in the phone's maps
            let q: String = place
                .chars()
                .map(|ch| if ch == ' ' { '+' } else { ch })
                .filter(|ch| !matches!(ch, '&' | '#' | '?'))
                .collect();
            p.hand_to(&["org.plentysoftware.maps"], &format!("geo:0,0?q={q}"));
        } else if let Some(g) = a.strip_prefix("group:") {
            lists::open(&w, p, &mut s, talk_logic::lists::kind::GROUP, g);
        } else if let Some(at) = a.strip_prefix("line:") {
            lists::open(&w, p, &mut s, talk_logic::lists::kind::CALL_DETAILS, at);
        } else if a == "timeline" {
            lists::open(&w, p, &mut s, talk_logic::lists::kind::TIMELINE, "");
        } else if let Some(lookup) = a.strip_prefix("gifts:") {
            lists::open(&w, p, &mut s, talk_logic::gifts::KIND, lookup);
        } else if !storage::act(&w, p, &mut s, &a) {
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
    // Speaker on the call bar: where the sound goes (DB-01)
    win.on_bar_speaker_pressed(with!(|w, p, s| {
        speaker_pressed(&w, p, &mut s);
    }));
    win.on_bar_open(with!(|w, p, s| {
        let _ = p;
        leave_for_call(&w, &mut s);
        w.set_screen(screen::CALL);
    }));
    win.on_call_back_to_app(with!(|w, p, s| {
        show_tab(&w, p, &s);
        s.call_opened_app = false;
        w.set_screen(back_from_call(&s));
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
            // where the sound goes (DB-01): Phone and Speaker, and Bluetooth or a headset when there's one
            "speaker" => speaker_pressed(&w, p, &mut s),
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
            "phone_menu" => press_menu(&s),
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
        // quick replies off (DA-04): Reply with a text goes straight to the phone's own reply
        let replies = if s.k.on(talk::settings::QUICK_REPLIES_ON) {
            lists::replies(&s)
        } else {
            Vec::new()
        };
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
                    // Ring a phone and I'm OK: who lets you ring and what's waiting are asked again on opening
                    if page == talk_logic::ring::PAGE {
                        household::settings_changed(phone.as_ref());
                    }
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
                // Instant sync, Only on Wi-Fi and Only while charging (Plenty Core 0.35.0): the shell answers them,
                // before any switch of the app's own
                if plenty_ui::sync_needs::toggled(key, on) {
                    show_settings(&w, &mut s);
                    return;
                }
                if shared_rows::toggled(&w, phone.as_ref(), key, on) {
                    return;
                }
                // Lock Simple mode (C-T11): turning it off asks for App lock's PIN first; the switch stays on until
                // the PIN is right
                if shared_rows::simple_pin(&w, &s, key, on) {
                    show_settings(&w, &mut s);
                    return;
                }
                if key == plenty_ui::data_lock::KEY {
                    data_lock_toggled(&w, phone.as_ref(), &mut s, on);
                    return;
                }
                if key == talk_logic::pages::SECURE_SCREEN {
                    phone.secure_screen(on);
                }
                // the "I'm OK" check's switches (X13): the server hears them, with the phone's zone
                if household::ok_check_toggled(&w, phone.as_ref(), &mut s, key, on) {
                    return;
                }
                // Ring a phone and I'm OK's switches (TALK-03): the server hears them too
                if talk_logic::ring::toggled(&mut s.k, key, on) {
                    save(phone.as_ref(), &mut s);
                    household::settings_changed(phone.as_ref());
                    show_settings(&w, &mut s);
                    return;
                }
                let f = s.f;
                if talk_logic::pages::toggled(f, &mut s.k, key, on) {
                    save(phone.as_ref(), &mut s);
                    // flip to silence and pocket mode (T15): the shell hears at once
                    if talk_logic::ringing::changes_moves(key) {
                        phone.apply_ringing_moves();
                    }
                    // the Favourites widget's look (N2): drawn again
                    if key == talk_logic::widget::NAMES {
                        phone.refresh_widgets();
                    }
                    // Plenty Connect's contacts in the phone's list too (0.25.8): the copies made or taken away
                    if key == talk_logic::storage::ALSO_PHONE_LIST {
                        storage::keep_mirrors(&w, phone.as_ref(), &mut s);
                    }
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
    win.on_wn_done(with!(|w, p, s| {
        news::done(&w, p, &mut s);
    }));
    win.on_clash_picked(with1!(|w, p, s, chosen: i32| {
        let _ = (&p, &s);
        w.set_clash_keep_label(plenty_ui::clash::keep_label(chosen).into());
    }));
    win.on_clash_keep(with1!(|w, p, s, chosen: i32| {
        let _ = (&w, &s);
        p.settle_clash(chosen.clamp(0, 1));
    }));
    win.on_clash_keep_both(with!(|w, p, s| {
        let _ = (&w, &s);
        p.settle_clash(2);
    }));

    // Back from a sub-screen
    win.on_sub_back(with!(|w, p, s| {
        // Back pops, never pushes (0.24.7)
        if matches!(w.get_screen(), screen::CONTACT | screen::CONVERSATION)
            && back_on_trail(&w, p, &mut s)
        {
            return;
        }
        match w.get_screen() {
            screen::HELP => w.set_screen(screen::TABS),
            screen::BIN => show_settings(&w, &mut s),
            screen::DIALPAD => {
                s.dial.clear();
                w.set_screen(s.before_sub.max(screen::TABS));
            }
            // a contact opened from a conversation's top bar goes back to it, and a conversation opened from a
            // contact's page back to the page (once: the page it goes back to then goes back to the tabs)
            screen::CONTACT if s.before_sub == screen::CONVERSATION && s.thread.is_some() => {
                if let Some(t) = s.thread.clone() {
                    open_conversation(&w, p, &mut s, t);
                    s.before_sub = screen::TABS;
                }
            }
            screen::CONVERSATION if s.before_sub == screen::CONTACT && s.person.is_some() => {
                if let Some(i) = s.person {
                    open_person(&w, p, &mut s, i);
                    s.before_sub = screen::TABS;
                }
            }
            // a contact or a conversation opened from a list (a call's page) goes back to that list
            screen::CONTACT | screen::CONVERSATION if s.before_sub == screen::LIST => {
                lists::show_again(&w, p, &mut s);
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

    /// Made-up contacts and calls as Android's rows give them: contact i has 0400 7ii iii, and the calls come from
    /// them and from 200 numbers nobody has.
    fn made_up(contacts: usize, calls: usize) -> ListRows {
        use serde_json::json;
        let mut rows: Vec<Row> = Vec::new();
        for i in 0..contacts {
            let id = (i + 1).to_string();
            let base = |mime: &str| {
                let mut r = Row::new();
                r.insert("contact_id".into(), json!(id));
                r.insert("raw_contact_id".into(), json!(id));
                r.insert("lookup".into(), json!(format!("l{id}")));
                r.insert("mimetype".into(), json!(mime));
                r
            };
            let mut name = base(talk_logic::rows::mime::NAME);
            name.insert("data1".into(), json!(format!("Sam Testperson{i}")));
            name.insert("data2".into(), json!("Sam"));
            name.insert("data3".into(), json!(format!("Testperson{i}")));
            rows.push(name);
            let mut phone = base(talk_logic::rows::mime::PHONE);
            phone.insert("data1".into(), json!(format!("04007{i:05}")));
            phone.insert("data2".into(), json!(2));
            phone.insert("data3".into(), serde_json::Value::Null);
            rows.push(phone);
        }
        let log: Vec<serde_json::Value> = (0..calls)
            .map(|i| {
                json!({
                    "id": i.to_string(),
                    "number": format!("04007{:05}", (i * 7) % (contacts + 200)),
                    "name": "",
                    "type": (i % 3) + 1,
                    "start": 1_797_377_400_000_i64 - (i as i64) * 1_800_000,
                    "sim": "",
                })
            })
            .collect();
        ListRows {
            want: Want {
                contacts: true,
                calls: true,
                texts: false,
            },
            contacts: rows,
            calls: serde_json::Value::Array(log).to_string(),
            ..ListRows::default()
        }
    }

    fn ui_with(rows: &ListRows, dir: &std::path::Path) -> Ui {
        let k = Kept::load(dir);
        let mut u = Ui::new(Flavour::Talk, k, Vec::new(), Rc::new(NoPhone));
        take_lists(&mut u, fresh_from(rows, 0, false));
        u
    }

    fn a_folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("talk-test-{name}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        d
    }

    #[test]
    fn each_number_finds_the_contact_the_old_search_found() {
        let dir = a_folder("index");
        let u = ui_with(&made_up(300, 0), &dir);
        let old = |n: &str| {
            u.contacts
                .iter()
                .find(|c| {
                    c.contact
                        .phones
                        .iter()
                        .any(|p| talk::numbers::same(&p.value, n))
                })
                .map(|c| c.contact.display(u.k.on("start_name_with_surname")))
        };
        for n in [
            "0400700005",
            "0400 700 005",
            "+61 400 700 005",
            "0400700299",
            "0400700300",
            "Private",
            "",
            "5",
        ] {
            assert_eq!(u.name_for(n), old(n), "{n}");
        }
        assert!(u
            .name_for("+61400700005")
            .is_some_and(|n| n.contains("Testperson5")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// TF-01 and TF-02: with 1,500 contacts and 2,000 calls, naming and colouring every call row (as the Calls tab
    /// does) looked through every contact twice per row, seconds on a phone: long enough for pinning to show
    /// Android's "isn't responding". Now each number is found at once.
    #[test]
    fn a_long_call_list_is_named_at_once() {
        let dir = a_folder("speed");
        let rows = made_up(1500, 2000);
        let clock = std::time::Instant::now();
        let u = ui_with(&rows, &dir);
        let scam = talk_logic::answers::ScamCheck::new(&u.k);
        let mut named = 0;
        for g in &u.lines {
            let Some(c) = g.first() else { continue };
            let known = u.name_for(&c.number);
            let _ = person_line(&u, &c.number, known.as_deref().unwrap_or(""));
            let _ = scam.verdict("61", &c.number, known.is_some());
            named += usize::from(known.is_some());
        }
        let took = clock.elapsed();
        assert_eq!(u.contacts.len(), 1500);
        assert!(named > 1000, "{named} of {} named", u.lines.len());
        assert!(took.as_millis() < 2000, "reading and naming took {took:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_kept_lists_leave_out_what_may_no_longer_be_read() {
        let dir = a_folder("cache");
        let fresh = fresh_from(&made_up(20, 30), 0, false);
        keep_lists(&dir, &fresh);
        let every = Want {
            contacts: true,
            calls: true,
            texts: true,
        };
        assert_eq!(kept_lists(&dir, every).as_ref(), Some(&fresh));
        let no_calls = Want {
            calls: false,
            ..every
        };
        let no_calls = kept_lists(&dir, no_calls).expect("kept");
        assert!(
            no_calls.lines.is_none(),
            "the calls stay as they were until they may be read"
        );
        assert_eq!(no_calls.contacts, fresh.contacts);
        forget_rows(&dir);
        assert!(kept_lists(&dir, every).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The first start after 0.24.1 draws from its copy of Android's raw rows (as 0.24.1 wrote it), keeps the lists
    /// typed and takes the old copy away.
    #[test]
    fn the_old_kept_copy_is_read_once_and_kept_typed() {
        let dir = a_folder("old-copy");
        let rows = made_up(30, 40);
        let value = |rows: &[Row]| serde_json::json!(rows);
        let old = serde_json::json!({
            "v": 1,
            "contacts": true,
            "calls": true,
            "texts": false,
            "group_rows": value(&rows.groups),
            "contact_rows": value(&rows.contacts),
            "call_log": rows.calls.clone(),
            "canonical_rows": [],
            "conversation_rows": [],
            "unread_rows": [],
        });
        std::fs::write(dir.join(LISTS_CACHE), old.to_string()).expect("written");
        let every = Want {
            contacts: true,
            calls: true,
            texts: true,
        };
        assert!(kept_lists(&dir, every).is_none());
        let read = old_kept_rows(&dir, every).expect("the old copy");
        assert!(!read.want.texts, "texts weren't kept, so none are read");
        let fresh = fresh_from(&read, 0, false);
        assert_eq!(fresh, fresh_from(&rows, 0, false));
        keep_lists(&dir, &fresh);
        assert!(
            !dir.join(LISTS_CACHE).exists(),
            "the old copy is taken away"
        );
        assert_eq!(kept_lists(&dir, every), Some(fresh));
        let _ = std::fs::remove_dir_all(&dir);
    }

    type Stamps = std::collections::BTreeMap<String, i64>;

    /// A load from made-up Android stores; `asked`: each query's store and how many ids it named.
    fn load(
        rows: &ListRows,
        stamps: &Stamps,
        before: Option<&Fresh>,
        asked: &RefCell<Vec<(String, usize)>>,
    ) -> Fresh {
        load_failing(rows, stamps, before, asked, &std::cell::Cell::new(0))
    }

    /// [`load`], with the next `fails` reads of the contacts' rows failing (Android's store threw).
    fn load_failing(
        rows: &ListRows,
        stamps: &Stamps,
        before: Option<&Fresh>,
        asked: &RefCell<Vec<(String, usize)>>,
        fails: &std::cell::Cell<usize>,
    ) -> Fresh {
        use serde_json::json;
        let query = |q: &Query| {
            asked.borrow_mut().push((q.uri.clone(), q.args.len()));
            if q.uri == talk_logic::rows::DATA && fails.get() > 0 {
                fails.set(fails.get() - 1);
                return None;
            }
            Some(match q.uri.as_str() {
                talk_logic::rows::CONTACTS => stamps
                    .iter()
                    .map(|(id, at)| {
                        let mut r = Row::new();
                        r.insert("_id".into(), json!(id));
                        r.insert("contact_last_updated_timestamp".into(), json!(at));
                        r
                    })
                    .collect(),
                talk_logic::rows::DATA if q.filter.is_some() => rows
                    .contacts
                    .iter()
                    .filter(|r| {
                        r.get("contact_id")
                            .and_then(|v| v.as_str())
                            .is_some_and(|id| q.args.iter().any(|a| a == id))
                    })
                    .cloned()
                    .collect(),
                talk_logic::rows::DATA => rows.contacts.clone(),
                _ => Vec::new(),
            })
        };
        let calls = |_: i32| rows.calls.clone();
        fresh_from(&read_rows(&query, &calls, rows.want, before), 0, false)
    }

    /// Declan's Pixel 6a (23 Dec): 5,237 contacts, read whole at every start, took most of a 5.7 s load, and the
    /// kept copy of Android's rows 2 s before the first frame. A load now reads again only the contacts changed
    /// since the last one (none, most starts), and the kept copy is the finished lists, read back at once.
    #[test]
    fn a_load_reads_only_the_contacts_that_changed() {
        let dir = a_folder("changed");
        let mut rows = made_up(5000, 50);
        let mut stamps: Stamps = (1..=5000).map(|i| (i.to_string(), 100)).collect();
        let asked = RefCell::new(Vec::new());
        let data_asked = |asked: &RefCell<Vec<(String, usize)>>| {
            let a = asked.take();
            a.into_iter()
                .filter(|(uri, _)| uri == talk_logic::rows::DATA)
                .map(|(_, ids)| ids)
                .collect::<Vec<_>>()
        };
        let first = load(&rows, &stamps, None, &asked);
        assert_eq!(data_asked(&asked), vec![0], "the first load reads them all");
        assert_eq!(first.contacts.as_ref().map(Vec::len), Some(5000));
        keep_lists(&dir, &first);
        let clock = std::time::Instant::now();
        let every = Want {
            contacts: true,
            calls: true,
            texts: true,
        };
        let kept = kept_lists(&dir, every).expect("kept");
        let took = clock.elapsed();
        assert_eq!(kept, first);
        assert!(
            took.as_millis() < 300,
            "reading the kept lists took {took:?}"
        );
        // nothing changed: no contact read, and the lists come out the same (nothing drawn again)
        let second = load(&rows, &stamps, Some(&kept), &asked);
        assert!(data_asked(&asked).is_empty());
        assert_eq!(second, kept);
        // one contact renamed, one deleted
        let (seven, nine) = (serde_json::json!("7"), serde_json::json!("9"));
        let name = serde_json::json!(talk_logic::rows::mime::NAME);
        for r in &mut rows.contacts {
            if r.get("contact_id") == Some(&seven) && r.get("mimetype") == Some(&name) {
                r.insert("data2".into(), serde_json::json!("Jo"));
            }
        }
        let kept_on = |r: &Row| r.get("contact_id") != Some(&nine);
        rows.contacts.retain(kept_on);
        stamps.insert("7".into(), 200);
        stamps.remove("9");
        let third = load(&rows, &stamps, Some(&second), &asked);
        assert_eq!(
            data_asked(&asked),
            vec![1],
            "only the renamed one is read again"
        );
        let by_id = |f: &Fresh| {
            let mut c = f.contacts.clone().unwrap_or_default();
            c.sort_by(|a, b| a.contact.id.cmp(&b.contact.id));
            c
        };
        let whole = load(&rows, &stamps, None, &asked);
        assert_eq!(by_id(&third), by_id(&whole));
        assert_eq!(by_id(&third).len(), 4999);
        assert!(by_id(&third).iter().any(|c| c.contact.given == "Jo"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Declan, 24 Dec: Messages sometimes showed only numbers, the names coming in a long time later. A contacts read
    /// that failed emptied the list (and the kept copy), and a contact a read missed was never read again.
    #[test]
    fn a_failed_contacts_read_never_empties_the_list() {
        let rows = made_up(50, 5);
        let mut stamps: Stamps = (1..=50).map(|i| (i.to_string(), 100)).collect();
        let asked = RefCell::new(Vec::new());
        let first = load(&rows, &stamps, None, &asked);
        assert_eq!(first.contacts.as_ref().map(Vec::len), Some(50));
        // one contact changed, and every try at reading it fails: the last list stays, stamps and all
        stamps.insert("9".into(), 200);
        let fails = std::cell::Cell::new(10);
        let kept = load_failing(&rows, &stamps, Some(&first), &asked, &fails);
        assert_eq!(kept.contacts, first.contacts);
        assert_eq!(
            kept.stamps, first.stamps,
            "the changed one is read next time"
        );
        // nothing to fall back on: no list at all, rather than an empty one
        let fails = std::cell::Cell::new(10);
        let none = load_failing(&rows, &stamps, None, &asked, &fails);
        assert_eq!(none.contacts, None);
        // one failure: tried again a moment later, and read
        let fails = std::cell::Cell::new(1);
        let again = load_failing(&rows, &stamps, None, &asked, &fails);
        assert_eq!(again.contacts.as_ref().map(Vec::len), Some(50));
        assert_eq!(fails.get(), 0);
    }

    #[test]
    fn a_contact_a_read_missed_is_read_again() {
        let rows = made_up(50, 5);
        let stamps: Stamps = (1..=50).map(|i| (i.to_string(), 100)).collect();
        let asked = RefCell::new(Vec::new());
        // Android's rows came without contact 7 (it changed while they were read)
        let mut short = rows.clone();
        short
            .contacts
            .retain(|r| r.get("contact_id") != Some(&serde_json::json!("7")));
        let first = load(&short, &stamps, None, &asked);
        assert_eq!(first.contacts.as_ref().map(Vec::len), Some(49));
        assert!(!first.stamps.contains_key("7"), "no stamp for one not read");
        let second = load(&rows, &stamps, Some(&first), &asked);
        let contacts = second.contacts.unwrap_or_default();
        assert_eq!(contacts.len(), 50);
        assert!(contacts.iter().any(|c| c.contact.id == "7"));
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
