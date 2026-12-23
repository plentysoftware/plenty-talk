# Plenty Talk, Phone, Messages and Contacts: status

**Version 0.23.1 (beta), a fix update, released 21 Dec 2026** (tag `v0.23.1`, `main` dd054b2; Talk 28; Phone, Messages and Contacts 26), on Plenty Core 0.34.0. Release run 50786326728 green; every APK on the family key `1a5e1a45…d83b` (checked again on the arm64 downloads); F-Droid lists 0.23.1 for all four (plenty-fdroid repo.yml 50790301012). Before it: 0.23.0 (21 Dec 2026, tag `v0.23.0`, `main` 61df794; every APK on the family key `1a5e1a45…d83b`).

## 0.24.2 (in progress, branch `talk-0242`): what was held
Cut from `talk-0241`'s head (bd13ec4, 0.24.1 ready, waiting on Plenty Core's tag `v0.34.2`); `talk-0241` is merged in again as it moves. Released straight after 0.24.1, once Plenty Core tags `v0.34.3`; until then Core is pinned by commit at `core-0343` ac78161 (its Check green: 0.34.2, the Screens walker's fix, and Format showing only date and time in the four apps).

- **Bluetooth names in the sound chooser (DB-01):** the first time Speaker is tapped with a Bluetooth device there and Android would still ask, Talk and Phone ask for Nearby devices through Plenty Core's permission flow (`plenty_shell::permission::fix`, `Need::NearbyDevices`: Android's own question), then open the chooser. A "no" opens it anyway, each device as "Bluetooth" without its name (two or more: "Device 1", "Device 2" under them), and the app doesn't ask again by itself. Settings › Permissions has a **Nearby devices** row (Talk and Phone; Allowed or Not allowed, read from the phone): a tap asks, or after two refusals opens the closest switch, watched, and the page shows the answer.
- **Call lengths on a call's page** (design 1.0.0 §3, held in 0.24.0's decisions): each answered call shows how long it lasted after its time ("Today 3:32 pm · 2:05"; an hour or more "1:02:05"), from Android's call log (Core's `call_log` already carried `duration`). A call no one answered shows no length. A call put in the bin and brought back keeps its length (it was written back as 0).
- **TALK-05: colours and call notes the same in all four apps and on every device** (Plenty Core 0.34.3's family store). `talk_logic::family_extras`: collection `talk-extras`, newest change wins both ways, a taken-away one kept as `null` so the removal travels. Keys say the same thing on every phone: `colour:p:<last nine digits>` once for each of the contact's numbers (no number: `colour:n:<name>`), `note:<last nine digits>:<the call's start>`; each phone puts them on its own contacts and calls (a `Book` from Android's contacts and call log). The family store is held by the first of the four here in the family's order (Talk, Contacts, Phone, Messages) and offered to the others through Core's door (`SyncApp::family_store`, members the four apps); the others reach it with `plenty_shell::family::family_store`. Each app keeps its own copy for its screens; an exchange (on opening and coming back, after each save, and in every Plenty Connect round: after the pull, and before the scan) sends what's newer here and takes what's newer there; the first one with a holder moves everything the app had (the migration; nothing deleted). The holder syncs `talk-extras` with Plenty Connect once the server's hello lists it (Connect 0.35.3), under the person's id (`rekey` before each push); a restore brings them back as they are. A contact's colour now keeps when it changed, a colour taken away is kept as taken away, and saving a contact with its colour unchanged changes nothing.
- **Start speed (Declan, 23 Dec: "still slow to load"):** measured on the Pixel 3a (made-up data: 1,503 contacts, 2,000 call lines), CI APK of round 3: cold `am start -W` 982 ms; the kept lists ready 221 ms and the first frame 565 ms after the app's start, with content (no blank list; the splash shows until then); warm 46–49 ms, the lists drawn at once; the refresh behind them took 2.4 s cold and 1.4 s warm. Part of that refresh time was TALK-05's exchange reading every contact and the whole call log again at each opening, alongside the list load. Now an opening, coming back or a save reads them only when something changed on either side (`exchange_with`; `talk_extras_seen:<holder>` marks what was already taken); each Plenty Connect round still looks at everything.
  - Round 5, for the cold start: the kept copy of the lists leaves out empty columns (most of a contact's data columns) and is read without copying each row again (it was 221 ms before the first frame); Talk's library is built for speed (`opt-level = 3`, was `"z"`), as the start parses and draws on one thread. Compared on the 3a: Notes and Calendar 0.22.0 (same Core and renderer) start cold in 245–377 ms; Talk 0.24.0 with no lists to show 262 ms; so the rest of Talk's second is its own lists.
- Versions: 0.24.2; Talk 31; Phone, Messages and Contacts 29.

Decisions: in "Decisions made for Declan" below (0.24.2).

## 0.24.1 (in progress, branch `talk-0241`): onto Plenty Core 0.34.2 (security and the app template)
Cut from `talk-0240`'s head (f8a0f8b, 0.24.0 ready). Released straight after 0.24.0, and only once Plenty Core tags `v0.34.2`; until then Core is pinned by commit at `core-0342-e` 633ce0a (its Check and release dry run green). Nothing a person sees changes except one permission (below).

- **rusqlite 0.41** in `crates/logic` (the takeover's reader of 0.20.4's databases), without its default features, as Plenty Core's plenty-store: two rusqlite versions can't both link SQLite. Talk calls none of Core's seal functions (`boxv1::seal`, `atrest::seal`, `atrest::seal_text`), so their new `Result` changes nothing here.
- **Android's backup and device transfer off:** the shell sets `allowBackup`, `fullBackupContent` and `dataExtractionRules`; Talk's own `allowBackup` line is gone from its manifest.
- **`android/permissions.txt`:** every permission the four apps' APKs ask for, each with why (the Build's `apk_check.py` fails on any other). Nothing a feature needs was removed. New: `BLUETOOTH` (Android 9 to 11, granted at install) and `BLUETOOTH_CONNECT` (Nearby devices) in Talk and Phone, so the sound chooser can show each Bluetooth device by its own name (DB-01; Core's call reader leaves the name empty without them).
- **`deny.toml`** is the template's: advisories (vulnerabilities and yanked crates fail; unmaintained ones used directly fail) and the family's licence list. The Build runs `cargo deny check advisories licenses` on the engine and logic workspace and on the app.
- **Every action pinned** to a full commit id with its version (`plenty-core/tools/pins.sh`, in the Build); the shared workflows pinned to the plenty-core submodule's commit (the Build checks the two are the same).
- **Workflows on Plenty Core 0.34.2's template:**
  - *Build:* Talk's own job held to the shared Build's shape (whisper.cpp for ARMv8.2 on arm64 and `android-bindgen.sh` on 32-bit, and four apps' APK folders, which the shared Build doesn't take): pins, the app lint (on `crates` and `android`: `docs/designs` has pictures of Settings pages that the lint would take for Settings icons), fmt, clippy and tests, cargo deny, the app's tests, Android clippy, the libraries and APKs, the C++ library check, and the permission and backup check. It runs on every push and pull request, and every step runs even after one fails, so one run shows every fault. The resolved `Cargo.lock` is kept in the run's downloads, with a warning when the committed one is out of date (it was: round 2 commits the one Build resolved, rusqlite 0.41.1, libsqlite3-sys 0.39.1, p256 0.14.0). rusqlite 0.41's `column_names()` gives an iterator (the takeover's reader takes it as one).
  - *Screens:* Plenty Core's shared Screens (`app-screens.yml`) on all four apps and the template's seven screens (small phone with large text is new), sharded, with `tools/screens_seed.sh` before each walk; plus Talk's own call step (Talk and Phone: a short walk, then `tools/screens_call.sh`) and speed check (Talk and Phone, `tools/screens_timing.sh` with 1,500 contacts and 2,000 calls), on the same APKs.
  - *Household:* as before, every action pinned (the template is made from Talk's).
  - *Release:* Talk's own four jobs held to the shared release's shape (`app-release.yml` names one app's APKs; Talk releases twelve): **build** unsigned (no secrets, `contents: read`), **sign** (`permissions: {}`, the `plenty-release` environment, nothing but download and upload, `zipalign` and `apksigner` from the runner's SDK, passwords through `env:`, every APK held to the family fingerprint `1a5e1a45…d83b`, twelve APKs), **publish** (`contents: write`), **tell-fdroid** (pinned). A dry run (Run workflow, dry run ticked) signs with a throwaway key and publishes nothing. Gradle's signing block is gone: Gradle builds the release unsigned. Plenty Core's `release_check.py` passes on it.
- Versions: 0.24.1; Talk 30; Phone, Messages and Contacts 28.

**Checks (23 Dec):** Build green on round 2 (00aff66, 51075374189: the 12 debug APKs hold to `permissions.txt` with backup and transfer off; cargo deny "advisories ok, licenses ok" on both; Cargo.lock up to date) and round 3 (47d9028, 51080162309). Screens 51075444676 (00aff66): Talk's call step (Talk, Phone) and speed check (Talk, Phone) **green**; 28 of the 64 walks pass and 36 fail on three findings, **all in Plenty Core's own Settings pages** and the same in all four apps (Other ways to sync › Sync through a folder › Lock the sync files › With the backup password; Backups › OK; Backups › Back up now › Never: each "did nothing twice"); the shared report job also ran out of its 20 minutes publishing 28 screens' reports (21 done). Household 51075453403: the same Lock the sync files finding and Plenty Connect › Encrypted link, On ("did nothing twice"). Nothing to fix in Talk: these wait for Plenty Core. Release dry run 51080223761: build green (12 unsigned APKs, right names); sign refused on the branch, as it must be (`plenty-release` is open only to `main` and `v*` tags).
- **Release environment:** `plenty-release` in plenty-talk, open only to `main` and `v*` tags (set 23 Dec). Secrets it uses: `PLENTY_KEYSTORE_B64`, `PLENTY_KEYSTORE_PASSWORD`, `PLENTY_KEY_ALIAS` (organisation secrets reach it; later moved into the environment by hand) and `PLENTY_RELEASE_TOKEN` (organisation, tell-fdroid).
- **0.24.0's round 6 taken in** (merged from `talk-0240`): Lock the sync files, the empty password box's OK, Back up now with no folder (the Screens findings above; Encrypted link was Core's, fixed in core-0341 da9edb4 and coming with `v0.34.2`). Core stays pinned at 633ce0a here.
- **Round 4 (23 Dec):** 0.24.0 released (`v0.24.0`, `main` 9269db7, on Core `v0.34.1`); `talk-0240`'s rounds 7 and 8 and the release merged in. Core pinned at `core-0342` 90d4e1e (0.34.1 merged into 0.34.2's track, plus "Back always arrives" and the app lint skipping docs); Screens' shared workflow pinned to the same commit. 0.24.1's own release note and this STATUS kept.
- **Next:** on `v0.34.2`, pin its commit here, one green round, release.

Decisions: in "Decisions made for Declan" below (0.24.1).

## 0.24.0 (in progress, branch `talk-0240`): Declan's approved redesign
Built from the inbox's `4-Apps/Talk/` design 1.0.0 with its approval (DA-01 to DA-06), part 2 1.1.0 with its approval (DB-01 to DB-07) and the feedback 1.2.0 (TF, TD, TH). Declan, 21 Dec 23:00: everything is approved; no approval pages.

**Round 1 (Talk's own side, on Plenty Core 0.34.0):**
- **Names (DA-02):** lists show the nickname, else the first name (Settings › Contacts › Names in lists: Use nickname first, on; Name to show: first, middle, surname or full). Calls, Messages, pinned people and Contacts use it; Contacts shows the whole name under a short one. Search still finds every part of the name, the nickname too.
- **Messages:** the preview setting (Settings › Messages › Message preview: None, the default; First line; Whole message, TD-02); unread conversations first and in bold until opened, read at once on opening (TD-03); the All, Unread and Read chips (TD-04).
- **A conversation:** quick replies as Core's chips in one sideways row, gone once you type (TD-05); the top bar's phone button, the person (their page, or the conversation's details for a group or a stranger) and a ⋮ with Mute, Pin, Archive, Search in conversation, Scheduled texts, Block, This is a scam, Delete conversation (TD-06); Search in conversation; the + in the light icon colour (TF-05) asking Photos, Camera or Files, and "This can't be sent by text message." for anything that isn't a picture (DB-06).
- **Quick replies (DA-04):** add, change, move up and down, remove; up to 10, no minimum; Settings › Messages › Offer quick replies turns them off everywhere (Reply with a text on a call then goes straight to the phone's own reply).
- **A call's page (TD-01):** a header card (picture, name, number) with Call, Text and Contact (Add for someone unknown), then that number's calls, each with its note; the ⋮ holds Copy number, Add to someone, Block number, This is a scam (or Not a scam) and Delete these calls (red). The scam check's words show at the top.
- **A contact's page (TD 7):** Edit and a ⋮ (Share by QR code, Pin or Unpin, Block, Delete) in the top bar; a header card with Call, Text and Email; cards for Phone numbers (each with a round Text button), Email, Address (tap for the map), Dates, Work, Notes, Groups, Calls and texts (the last three, then See all) and For this person (each number's SIM, Ringtone, Message sound, Emergency contact as a switch); thin lines between rows.
- **Pins (decision 1, TH-01 to TH-03):** pinned people on all three tabs through Android's starred flag (as 0.23.1); holding one opens Call, Text, Copy number, Open contact, Unpin; Pin someone's search says "No one matches …" when nothing matches.
- Every menu from Rust is Plenty Core's one centred menu (`menu_glue!`).
- Versions: 0.24.0; Talk 29; Phone, Messages and Contacts 27.

**Round 2 (on Plenty Core `core-0341-l1` 126804f, pinned by commit until `v0.34.1` is tagged):**
- The call bar is Core's band at the very top of every tab and page, above the top bar: the person's picture and short name, the time, Mute, Speaker and the red hang-up; green (or the accent the person chose), orange while muted (DB-02, DB-07). Beside the tabs on a wide screen, its colour runs across the top of the right-hand side too.
- Speaker, on the band and on the call screen, opens the sound chooser: Phone, Speaker, each Bluetooth device by its own name, a wired headset when one is in, the one in use ticked; a tap moves the sound at once (DB-01). The Speaker key is on whenever the sound isn't on the earpiece.
- Silence on a ringing call, a second call too: the screen stays up and says "Ringing silenced" (DB-05).
- Unread conversations show the count under the time as an accent badge (TD-03); the counts come from one extra query of the unread texts.
- The conversation's top bar: call, the person's picture (their page), then Core's own ⋮ (TD-06).
- Header cards are Core's HeaderCard; menus with a ticked row show the choice circle (Core).

**Checks (round 2, c443518):** Build 50813110581 green; Screens 50814801798 green (all 24 walks; the phone timing job's first try was over, warm 1,113 ms, and its rerun was well under, warm 613 ms: the emulator varies, as on main's 0.23.1 run 50786325961, warm 1,121 ms); Household 50814808953 started by hand on the branch.

**Pixel 3a click-through (c443518's debug APK, 22 Dec):** first open, the three tabs (switches 42 and 55 ms; cold start 823 ms to Android, first frame 286 ms; warm 211 ms), the contact page (header card, cards, ⋮: Share by QR code, Unpin and Pin, Block, Delete; Emergency switch and its lock-screen question), a call's page (card, ⋮, Copy number, Contact), a new conversation (picture button, ⋮, + menu, quick replies), Settings › Messages (Message preview's choice circles, Offer quick replies, Quick replies' Move up and down) and › Contacts (Names in lists), the pinned hold menu and Pin someone's "No one matches". The phone has no texts, so the unread layout was checked on the emulator only; the call band and sound chooser need a real call (Screens' call step covers the band).

**Round 3 (fixes from the click-through):**
- Search in conversation had no words in its box and no keyboard: it says "Search in conversation" and opens with the keyboard up.
- Two pinned people with the same first name (five Alexes) all read "Alex": a short name that two pinned people share shows their whole names.
- Back from a conversation opened from a contact's page went to the tabs: it goes back to the page; Back from a contact or a conversation opened from a call's page goes back to that page; a page drawn again in place (a search, a pin) keeps where Back goes.
- The message box sat under Android's gesture bar: it keeps above it (and above the keyboard while it's up).

**Round 4 (Core pinned at `core-0341` 6c0906d):** holding a row opens Plenty Core's hold menu, titled with the row's name: a call (Call, Text, Copy number, Add to contacts for someone unknown, Block or Unblock, Delete), a conversation (Pin or Unpin, Mark as read or Mark as unread, Mute or Unmute, Archive, Delete) and a contact (Call, Text, Pin or Unpin, Share, Delete). Mark as unread makes the newest text in unread again in Android's store (only the default texting app may).

**Round 5 (from the Pixel 3a check of round 4b, 7ceee67):** the holds work on all three tabs (call rows, Add to contacts for an unknown number, contact rows with Share); the round 3 fixes hold (search in conversation opens with its words and the keyboard; Back from a conversation goes to the contact it came from; pinned Alexes show whole names). Two fixes: Back after closing the conversation's search closed the app (the search box had the focus, and it was gone), and a contact's hold menu was titled with the short name ("Alex"); it's the whole name now.

**Checks on round 5 (16dbf21):** Build 50857516049 green. Screens 50857587094 and Household 50857593511 fail only on Plenty Core 6c0906d's new "seen, never walked" check: Core's Settings shows the Format page twice (top level, in Make it yours' section, and inside Language and region). The walk opens it first under Language and region, and then lists the second copy's eight rows as never walked, in every app and every variant. Talk can't fix this without changing Core's pages or the check; it needs Core to fix it (drop one Format, or have the walk count a page it already walked). Screens' phone timing job failed once ("no tabs found at the bottom") and passed on a rerun.

**Round 6 (Core pinned at `core-0341` da9edb4, round 17: Encrypted link shown, not tapped):** three rows of Core's shared Settings pages that Talk didn't answer, found by the seven-screen walk (Talk 0.24.1's Screens 51075444676):
- Other ways to sync › Sync through a folder › Lock the sync files opens its choice (With the backup password, With a password of their own, Not locked; the one in use ticked): the backup password needs one set (else it says so), their own asks for it, Not locked asks first. Kept by Plenty Core's `Keep::set_lock`.
- The password box's OK with nothing typed closes it as Cancel does and says "No password was typed, so nothing was changed." (round 7: in round 6 it said why and stayed open, and the walk then tapped Back up now behind the open box, 10 of talk-0240's Screens 51106138713 walks).
- Backups › Back up now with no folder chosen opens Android's folder picker first, then backs up there.

**Still waiting on Plenty Core:**
- (done in round 4) the row hold menus, on Core's PeopleRow `has-hold`/`held()` (core-0341 6c0906d).
- the app's Text size on top of the phone's (L2.1) and row lines in Settings (L2.3).
- Release: only on the tag `v0.34.1`.

## 0.23.1 (Declan's feedback on 0.23.0, TF-01 to TF-04)
- **TF-01 pin "crash":** Android's "isn't responding" (5 s without an answer). Pinning read every contact and call again on the screen's thread; with 1,503 contacts and 2,043 calls on the Pixel 3a it froze past 5 s (am_anr logged). Pinning now stars at once and reads again in the background.
- **TF-02 and TF-03 speed:** every list was read and built on the screen's thread; each call row searched every contact's numbers twice; every tab switch, keystroke and resume rebuilt everything. Now: the first frame from the lists kept last time, loads off the screen's thread, one number index, the scam check made once, each tab keeps its rows, rows updated in place.
- **TF-04:** the message box sits above the keyboard (Core's `PlentyTheme.keyboard`).
- **Speed check:** Screens' timing job (1,500 contacts, 2,000 calls, made up) fails above a 1 s warm first frame or a 300 ms tab switch; the app logs "time: …" lines. **Pixel 3a** (1,503 contacts, 2,043 calls): cold start 10 s → 1.2 s, back-then-open 8.1 s → 0.53 s, switch to Calls 2.05 s → 26 ms, pinning no longer freezes.

## What it does now
Calls, texts and contacts in one app (Talk), or apart (Phone, Messages, Contacts), from one Rust codebase. Contacts, calls and texts stay in Android's own lists; Plenty Connect, a paired device or a folder keep them in step. Everything 0.20.4 had is here (feature list: this file's history, 0.22.0).

## Recent (0.23.0, UI round)
- Joining, syncing and status are Plenty Core 0.34.0's: the join page with its loading bar until your things are down, then Got it; one sync every 15 minutes; Sync now that tells the truth; all four joinable through each other.
- The kept state is merged field by field (Talk no longer forgets it joined); a joined app never shows first open.
- No doubles: the same contact, call or text is linked, not made twice; only the first joined of the four writes Android's stores; the others sync their own private contacts.
- Delete safety: a contact whose id moved elsewhere is moved, never deleted; a delete never takes what this phone's own record holds; a mass delete waits for Remove or Keep.
- The family look: Core's people row, round dial keys, the one call screen, the call bar under the top bar, round quick actions on the contact card, top-bar actions by kind.
- Allow contacts when the permission is missing; an unknown caller's number once; the call notification quiet over Talk's own call screen.

## Decisions made for Declan
- **0.24.2 (what was held, 23 Dec):**
  - Nearby devices is asked once, by itself, the first time Speaker is tapped with a Bluetooth device there (Standard §6.12: at first use, Android's own question); after that only from Settings › Permissions, so a call is never interrupted twice. Before Android 12 there's nothing to ask (Bluetooth names are allowed at install), and the row reads Allowed.
  - Two or more Bluetooth devices without names read "Device 1", "Device 2" under "Bluetooth", so they can be told apart; there's no message sending people to Settings (§6.12).
  - A call's length is written as the call bar's running time (m:ss, h:mm:ss), as the design drew it.
  - TALK-05: a colour is keyed by each of the contact's numbers (by name for a contact with no number), so it finds the same person on another phone; two contacts sharing a number (a home phone) share its colour, the newest winning. A note is keyed by its call's number and start time, and waits until that call is in this phone's log. Colours and notes still travel inside the contacts and calls records too, as before.
  - An opening or coming back looks only at what changed in the family store since last time; a note whose call wasn't in this phone's log yet is looked at again in the next Plenty Connect round.
  - The family store's holder is the first of the four installed with 0.24.2 (Talk, Contacts, Phone, Messages), joined or not, so colours and notes are shared on the phone before anyone joins; it's the one that syncs them. Sync with another device and the folder carry them inside the contacts and calls records, as before.
- **0.24.1 (Plenty Core 0.34.2's move, 22 Dec):**
  - Bluetooth names in the sound chooser: `BLUETOOTH` (up to Android 11) and `BLUETOOTH_CONNECT` are declared in Talk and Phone, not asked for; asking for Nearby devices would be a new question on screen, so it waits for a design. (0.24.2 asks for it: Declan, 23 Dec, everything is approved.)
  - Build and Release stay Talk's own jobs held to the shared shape (the template's guide allows it for an app that releases several apps); Screens uses Core's shared workflow with Talk's call step and speed check beside it; the app lint runs on `crates` and `android` (not `docs/designs`, whose pictures of Settings pages it would take for icons).
- **0.24.0, from the documents (21 Dec, Declan: decide by the Standard):**
  - Quick replies' defaults stay the five the app has always had ("the defaults are the ones in today's app"); the approval note's list of six was a reading of the design picture.
  - Contacts' list shows the short name (DA-02) with the whole name under it when they differ, so two people with the same first name can be told apart; the letters still follow the whole name.
  - The conversation's person button opens their contact page; for a group or a number no one has, it opens the conversation's details (People, Mute, Archive, Scheduled texts), as ⓘ did.
  - Scheduled texts stays in the conversation's ⋮ (it was on the details page) so no feature is lost.
  - Files in the + menu send a picture as a picture message; anything else says "This can't be sent by text message." and nothing is sent. Camera asks for the camera first (Android refuses the camera app otherwise).
  - Deleting a contact from its ⋮ goes to the bin with Undo, as before (no extra question).
  - A call's page shows no call lengths: Talk's call list doesn't read them yet. (0.24.2 shows them.)
  - Turning quick replies off hides them in conversations and on an incoming call (Reply with a text opens the phone's own reply).
  - The one-colour launcher icons: Talk, Phone, Messages and Contacts already have theirs (`ic_launcher_monochrome.xml`, from plenty-fdroid's `make_icons.py`), so the Logos folder's drafts, made for apps that lacked one, aren't swapped in.
  - The call band on a wide screen with a page beside the tabs: the band sits over the tabs, and its colour carries across the top of the page beside them, so the status bar is one colour.
  - The unread badge counts the unread texts in Android's store (one extra small query with the lists); the kept copy for the first frame keeps them too.
- **0.24.0 design approved by Declan (21 Dec)** with changes, in the inbox's `4-Apps/Talk/20261221 Talk 0.24.0 design approval 1.0.0.md`: pinned people on every tab, synced through Android's starred flag; the original tab icons; names by nickname or first name (a setting); the family's choice circles; quick replies editable (up to 10, can be turned off); proportions as drawn. Built in 0.24.0 from that doc.
- **TALK-05 held (coordinator, 20 Dec; Declan may override).** One home app holding every store for all four needs a Core "Talk family store" provider and a takeover pass (about 2 days of Core work and a Talk round). For now each app keeps its own bin, extras and settings.
- **Colours and call notes** set in Contacts, Phone or Messages on Android's contacts and calls stay on that phone until TALK-05 (an overlay needs a new server collection).
- Another phone's records come back under `from_<device>_<id>` ids, so they can never be written over this phone's rows.
- Doubles made before 0.23.0 aren't merged by themselves (Find duplicates, the person choosing).
- **The lists are kept for the next start** (0.23.1) in the app's own private folder (`files/lists-cache.json`), as Android gave them; a list whose permission was taken away is left out and forgotten.
- **Screens' timing data is made up by the debug build itself** (opened at `seed:<contacts>:<calls>`); a release build ignores it.

## Held
- TALK-05 (above): Talk's side prepared in 0.24.2; wired once Plenty Core 0.34.3's family store is there. Restore promises stay out of public text until the restore check (Core 0.34.1) passes.

## Test first
1. Join through the Connect app: loading bar, Got it, home; reopen a few times, never first open. Two of the four on one phone: contacts not doubled.
2. A call: the call screen and bar; the contact card's Call, Text, Email, More, Share. Pin someone with a full phone: no freeze.

## Next
0.24.0's round 2 onto Core 0.34.1's pieces (above); TALK-05's shared home; Core 0.34.1's restore check and template workflows.
