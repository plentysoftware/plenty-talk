# Plenty Talk, Phone, Messages and Contacts: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-talk/releases/tag/v0.22.0 (pre-release, beta), from `main` 8606432, Release run 50441455631.
- **Signing:** all twelve APKs (Talk, Phone, Messages and Contacts; arm64, armv7, x86_64 each) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50443733373 green (Talk's own 50443114515 was cancelled while queued, as the next one takes every app's newest releases); https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0 for Talk, Phone, Messages and Contacts.
- **Website:** plentysoftware.org deploy.yml 50446206769 green; plentysoftware.org/apps/talk/, /phone/, /messages/ and /contacts/ show 0.22.0.
- **Old releases:** 0.20.4 deleted; 0.21.0 kept as the fallback. Tags kept.

**0.22.0 (beta), released 19 Dec 2026** (tag `v0.22.0`). Before it: 0.21.0 (17 Dec, Rust, tag `v0.21.0`); before it 0.20.4 (Kotlin, tag `v0.20.4`). Version codes 0.22.0: Talk 26, Phone, Messages and Contacts 24 (×10 + 1, 2, 3 per processor).

## 0.22.0 (18 Dec, the alignment round)
- **Plenty Core 0.32.0** plus plenty-core#16 (`talk-roles`, d416096: the phone and texting roles read from Android's `RoleManager`; `Telephony.Sms.getDefaultSmsPackage` said nobody, so the Messages banner and the role question never went away). The submodule points at d416096 until #16 is merged. Slint from `tools/slint.sh`; GPL-3.0-only; `sync_restoring` with Talk's own restore (`sync::Restore`: only an old install on this same phone, whose local ids are still Android's rows here; another phone's come down as another device's); Other ways to sync's `open_phone`/`open_folder` and Transfer's six buttons answered (`more::transfer_action`, `backups::everything`/`bring_in_bytes`).
- **The Pixel's broken items (findings 1.2.0 §14 and §28):** the stuck banner and the role question (Core #16); a new contact goes to the account most contacts are in, or the one chosen in Settings › Accounts, the others tried when one turns it away (Android 16 refused "this phone"), and the permission is blamed only when it isn't given; Back: the window takes the focus back on every screen change (`changed screen`); Paste a join link is back; Back from Join or Bring in a backup on first open goes back to first open (Bring in a backup went to the tabs); Sync with another device opens its page; a number kept twice shows once.
- **UI items:** one main action while a tab is empty (no +, no search, no chips); New contact asks the name before the colour; the dialpad's 1 reads "1. Hold for voicemail"; Settings' search finds rows on every page; Settings › Voicemail has Voicemail messages and Call voicemail (the walk stopped at a page with a row of its own name); Blocking is "Blocking and scams".
- **Alignment findings part 3 §1:** the Pin row's + picks someone to pin; Transfer between devices works; empty screens; speed dial's keys pick a contact, Set and Add say what to type when the box is empty, a quick reply opens to change it; What this app sends (contacts, call history, texts) honoured by Plenty Connect, the paired device and the folder (`sync::SENDS_FILE`); Screens pictures in True black (seed); Screens up to 180 minutes; Household walks again after a reinstall and joining again.
- Runs: see the end.

## 0.22.0, second pass (18 Dec evening, Talk first)
- **Plenty Core:** branch `talk-core` = `core-0320` (v0.32.0 to be) with `talk-roles` (plenty-core#16) merged, plus Talk's pieces on top: `notify::show_with_reply` (Reply typed in a notification, Android's RemoteInput), `telecom::act` `silence` (TelecomManager.silenceRinger), `telecom::fetch_voicemail`, `widget::opened_stream` (a picture shared in). These four need merging into Plenty Core (a PR from `talk-core`) before the release points at a tag.
- **Contacts' Accent:** the colour dialog was the contact editor's (a person's picture, From the photo, Automatic changing the contact being edited); Make it yours' colours now get a plain swatch and no contact buttons, and Back to the app's own colours (`reset_colours`, which no app answered) works.
- **Scam reports** sync as Plenty Connect 0.35.0 (`connect-0350`) keeps them: id `<person>.scam.<last nine digits>`, data `{number, at}`, private; ones made before joining move to the person's id before they're sent; Not a scam deletes the report on the server too. Tested against the server's id rule (`plenty_model::ids::may_make_id`).
- **The call screen against 0.20.4's CallActivity:** Keypad (it did nothing) sends DTMF tones; Swap and Merge are separate with two calls (Swap only worked inside a group call); Manage for a group call; Sound picks Bluetooth or a headset when there are more than two routes; Silence really silences (it sent a key-up); Reply with a text declines with a quick reply; Hold acts on the call shown.
- **Text notifications against 0.20.4's NotificationHelper:** Reply (with the quick replies as choices), Copy the code, Mark as read (there were no buttons); muted conversations stay quiet (mute was ignored); opening a conversation marks it read and takes its notification away (texts stayed unread).
- **Quick replies:** 0.20.4's five defaults until the list is changed (none were offered).
- **Openings:** `tel:` links open the dialpad with the number; `sms:`/`smsto:`/`mms:` links open the conversation with the body; shared words and pictures go into a new text; notification taps (`calls`, `text:<number>`) and all of these while the app is already open (Resume and `took_new_intent`). Before, every one of these just opened the app.
- **Voicemail** not on the phone yet is fetched from the carrier's voicemail app.
- **Two columns on a tablet or sideways** (part 3 §0.8, branch `talk-twocol`): Plenty Core 0.33.0's rule (`list_detail::wide`: 840px across, or 600px across held sideways); the tabs on the left at Core's list width, and a conversation, a person or a list opened from them on the right, with "Choose a conversation to read it here" until one is chosen. Opened from Settings, a list fills the screen as before.

## Plenty Core 0.33.0 (branch `talk-033`, on `core-features`)
- **Join Plenty Connect** is Plenty Core's one flow (`join_glue!`, `open_join` with the shell's `ShellJoin`): "Use Plenty Connect?" when another Plenty app here is joined (one tap joins as the same person), else Scan the QR code and Paste a join link on one page. First open's Join Plenty Connect and Settings › Plenty Connect › Join Plenty Connect both open it; a scanned or pasted link goes to Talk's own join screen. Talk's own paste dialog and its scan-to-join are gone; a `plentyconnect://join` link opened from outside is read with `JoinLink::read`.
- **Help** is the app's own page (`HelpScreen`): Talk's questions (default app, where things are, the scam check, voicemail), then the family's, More help on the web (plentysoftware.org, never GitHub) and Send feedback. **Send feedback** is its form (`FeedbackScreen`): Email it or Report on GitHub, with the app's version and the phone's model only when ticked.
- **On the lock screen** (Settings › Messages): what a new text's notification shows on a locked phone: everything, only "New message", or nothing (`lockscreen::set_lock_screen`).
- **Back to the app's own colours** goes through Plenty Core's own setting (`RESET_COLOURS`); Settings keeps its scroll place for Back (Core).

## Feature parity (0.22.0)
Against 0.20.4 (README, `docs`, its activities and Fossify's settings keys) and everything agreed since. ✓ built and tested in the logic or engine; ◐ built, waits for the Pixel.
- ✓ Calls list, grouping, Needs you, call notes · ✓ filter All/Missed/Incoming/Outgoing and search (0.22.0) · ✓ select calls to delete, Clear call history (0.22.0) · ✓ deleted calls and texts to the recycle bin (0.22.0)
- ✓ Call details: each call and its note, Call, Text, Add a contact or Add to someone, Copy, Block/Unblock, This is a scam/Not a scam, Delete (0.22.0)
- ◐ Dialpad, speed dial (keys pick a contact, 0.22.0), the call screen, the call bar, hold, merge and swap as two buttons, conference and Manage, the in-call keypad's tones, Sound to Bluetooth or a headset, Silence, Reply with a text (0.22.0) · ◐ missed-call notification with Call back and Text · ✓ `tel:`, `sms:` and `smsto:` links, shared words and pictures (0.22.0)
- ✓ Blocking: blocked numbers (list, add, import, export), from call details and a conversation · ✓ blocked words (0.22.0) · ✓ block unknown and hidden numbers · ✓ Silence unknown callers
- ✓ Scam checks (patterns and your own reports, no list) · ✓ Suspicious number and Potential scam on calls and conversations (0.22.0) · ✓ send scam numbers to voicemail
- ◐ SIM per number (with two SIMs a contact's page picks it; otherwise Android asks)
- ✓ Voicemail list, play, delete, Turn into words on the phone · ✓ Call voicemail
- ◐ Text notifications with Reply (quick replies offered), Copy code and Mark as read; quiet while muted (0.22.0) · ✓ Conversations, picture messages, reactions, one-time codes, quick replies (add, change, remove; 0.20.4's five to start), archive, drafts, delivery reports, long and group texts as MMS, carrier's size
- ✓ Message actions: Copy, Forward, Delete (0.22.0) · ✓ delete a conversation (0.22.0) · ✓ pin conversations to the top (0.22.0, 0.20.4's `pinned_conversations`) · ✓ search conversations (0.22.0)
- ✓ Scheduled texts (the clock beside Send, 0.22.0; a conversation's details › Scheduled texts) · ✓ mute 1 to 24 hours or until unmuted · ✓ a message sound per person and per group
- ✓ Contacts: every account in one list, private contacts, groups and their chips, Favourites chip (0.22.0), a contact's groups switched on Edit contact (0.22.0), Edit contact, colours, timeline, vCard in and out, Share by QR code
- ✓ Accounts: which accounts show, where new contacts go (0.22.0) · ✓ Tapping a contact: open, call or edit (0.22.0, `on_contact_click`) · ✓ Open on a tab (0.22.0, `talk_start_tab`)
- ✓ Emergency contacts · ✓ Find duplicates and merge · ✓ Birthdays in Plenty Calendar · ✓ ringtone per person · ✓ the Family group (household's shared contacts)
- ✓ Pin someone from the Pin row's + (0.22.0) · ✓ pinned people (up to 8)
- ✓ Plenty Connect (Plenty Core 0.33.0's Join: Use Plenty Connect on this phone, scan or paste; join screen from a link), What this app sends (0.22.0), restore after a reinstall (0.22.0) · ◐ Sync with another device, sync through a folder · ✓ Backups, Your data, Transfer between devices (0.22.0) · ✓ recycle bin
- ✓ App lock, Hide from screenshots · ✓ Make it yours, Accessibility, Language and region, Format, Notifications, Permissions, About, Help, Send feedback (its own form, 0.22.0), Help (its own page, 0.22.0), On the lock screen (0.22.0), Settings search (0.22.0)
- Left out, with the reason: 0.20.4's `auto_backup` and `auto_backup_contact_sources` (Fossify's contacts backup) are replaced by Settings › Backups, which backs up contacts, calls and texts; `mms_file_size_limit` is replaced by "as big as the carrier allows" (0.21.0 decision). A new contact group is made in its account (Google Contacts, DAVx⁵: a group belongs to an account); Talk puts people in and out of the groups there are.

## Left, and why
- **Old GitHub releases** (v0.20.1 back to v0.1.0, 23; Standard §16.5 keeps two): deleting them was refused by this session's permission check (a destructive action). Needs the main session or Declan: `for t in v0.20.1 v0.20.0 v0.9.0 v0.8.4 v0.8.3 v0.8.2 v0.8.1 v0.8.0 v0.7.4 v0.7.3 v0.7.2 v0.7.1 v0.7.0 v0.6.3 v0.6.2 v0.6.1 v0.6.0 v0.5.0 v0.4.0 v0.3.0 v0.2.0 v0.1.1 v0.1.0; do gh release delete "$t" --repo plentysoftware/plenty-talk --yes; done` (tags stay).
- **Update test** (findings part 3 §0.3): `.github/workflows/update-test.yml` with `tools/update_test.sh`, run by hand after the release: each app installed over 0.20.4 (the Kotlin release) and 0.21.0, and 0.20.4 straight to the newest, started and still running without a crash each time. Filling 0.20.4 with made-up data first needs a driver for its Kotlin screens; the takeover itself is tested byte for byte in `crates/logic/src/takeover.rs`.
- Scam reports reach other phones once the household's server runs Plenty Connect 0.35.0 (`connect-0350`, PR #13); until then they wait on the phone.

## Held, with a suggestion
- A Kotlin member on the same phone keeping the Family group too would pull a second copy until it updates.
- Scheduled picture messages from 0.20.4 go as their words; a scheduled group text goes to each person as a text.

## Decisions made for Declan
- 18 Dec: new contacts go to the account most contacts are in until one's chosen (Settings › Accounts › New contacts go to), with the others tried in turn. Deleted calls and texts go to the recycle bin when it's on, as 0.20.4. What this app sends' switches stop a kind syncing both ways (not only sending). After a reinstall only an old install on the same phone is taken back as this phone's.
- 17 Dec and before: see this file's history (scam check without a list, Family group as private contacts, backups carry the bin, Screens pictures set up past first open).

## Part B checks (the Pixel, later)
Every screen in all four apps with Talk as the phone and texting app; the banner gone; New contact saved; Back on every page; Paste a join link; pairing and folder sync; Transfer's buttons; call details' actions; Select calls and Clear call history; blocked words; Copy, Forward and Delete on a text; Delete conversation; pinned conversations; scheduled text from the clock; Accounts; pin from +; speed dial pick; Contacts' Accent; a SIM per number on a dual-SIM phone; App lock.

## Runs

**0.22.0 ready on `rust` 0a502777 (19 Dec):** Build 50295594508 green, Screens 50295594536 green (all four apps, every variant: normal, dark, small phone, large text, sideways, tablet), Household 50295594318 green (joined, then uninstalled, reinstalled and joined again with a new code). Plenty Core: `talk-core-033` 274d863 (`core-features` with the camera line in Join's pinned part); the submodule moves to `core-features`' tip once 274d863 is merged there, then to the v0.33.0 tag.

After the debug key (e05337c8, 19 Dec): Build 50316993203 green, Screens 50316993211 green.

Earlier this round: Build 50284218937 green on eb0c2c3 (its Screens failed only Join's camera line sideways and at large text; its Household's reinstall walk used a join code past its 15 minutes); Screens 50271502086 green on 59db80c.

**Phone round (19 Dec): done** on the Pixel with Declan's approval (findings 1.3.0 §29). The four `.debug` apps were uninstalled and installed again with e05337c8's build (the fixed debug key), their data put back with `run-as` (backup kept in `~/phone-tmp/talk022/backup`), permissions and the phone and texting roles given again. Fixed in one push: the tabs' column centred sideways and on a tablet (now on the left); Call voicemail with no number from the carrier (now a `voicemail:` call, Plenty Core `talk-core-0331`: v0.33.0 with `telecom::place_call("voicemail:")` and the screens check going wide when Android turns a sideways screen back); Reset all settings (asks, then puts the look back); a hidden-number call's blank name; empty conversations listed; accounts' raw types; call rows' and dialpad suggestions' screen-reader words. Core's: chips read twice and Help's answers not read out (for the Core helper); "Use Plenty Connect?" needs the release key, so only a release build shows it. Not testable on the phone (nothing came in): text notifications' buttons, the call screen's Keypad, Swap, Merge, Sound and Reply with a text.

**Green for release on `rust` ce63ce4e (19 Dec):** Build 50420984211, Screens 50420984217 (two jobs re-run after GitHub couldn't fetch Plenty Core; every variant green), Household 50420983429. Plenty Core `talk-core-0331` 05a0954 (v0.33.0 with `place_call("voicemail:")` and the screens check going wide when Android turns a sideways screen back): for the Core helper to take into 0.33.1.

v0.33.0's own runs (0a0a7609): Build 50371861190 green; Screens 50371861042 red only on Messages sideways ("pictures are upright": the emulator didn't turn); Household 50371859760 red on joining ("Can't reach the server" in the emulator) and its rerun 50385352362 never started (GitHub couldn't fetch Plenty Core). The phone round's push runs all three again.

Not released (the main session releases).
