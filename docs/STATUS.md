# Plenty Talk, Phone, Messages and Contacts: status

**Version 0.24.1 (beta), faster to open and safer underneath, released 24 Dec 2026** (tag `v0.24.1`, `main` b0c5125, the merge of ce9e2e5; Talk 30; Phone, Messages and Contacts 28), on Plenty Core 0.34.2 (`v0.34.2`, 862de45). Release run 51372607830 green; all 12 APKs on the family key (`1a5e1a45…d83b`). The last round (ce9e2e5): Build 51332460288, Screens 51332461995 (64 walks, calls; warm first frame Phone 740 ms, Talk 800 ms) and Household 51332468223 green. Update test on the Pixel 3a (5,103 contacts, 2,000 calls): Talk, Phone and Messages 0.24.0 → 0.24.1 in place, settings and permissions kept; Phone's first frame about 340 ms from the kept copy (82 ms to read), lists filled 260 ms later with nothing changed (0.24.0: about 1,000 ms and 4.4 s).

**Version 0.24.0 (beta), the approved redesign, released 23 Dec 2026** (tag `v0.24.0`, `main` 9269db7; Talk 29; Phone, Messages and Contacts 27), on Plenty Core 0.34.1 (`v0.34.1`, ee91a1b). Release run 51197251841 green; all 12 APKs on the family key `1a5e1a45…d83b` (checked on the downloads). Update test on the Pixel 3a: Talk, Phone and Messages 0.23.0 → 0.24.0 in place (arm64), Talk opens (first frame 217 ms) with its settings kept, tabs switch (14 ms), no crash. Before it: 0.23.1 (21 Dec 2026, tag `v0.23.1`, `main` dd054b2).

## 0.24.1 (released 24 Dec, branch `talk-0241`): onto Plenty Core 0.34.2 (security and the app template)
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
- **Round 5 (23 Dec):** Core pinned at `core-0342` f60bac8 (the commit `v0.34.2` is to be tagged on: two walker fixes on top of 90d4e1e), the shared Screens workflow with it. Round 4's checks on 90d4e1e: Build 51208658103 green; Screens 51208657938 had 63 of 64 walks green before it was cancelled to free runners for Core, the one red walk (messages, small-phone, 1/2) an emulator flake ("bad color buffer handle", nothing drawn); Household 51208662896 cancelled with no problems found up to then.
- **Round 6 (23 Dec):** Core pinned at `core-0342` 6043883 (what `v0.34.2` is to tag: the window-level Back focus taken out again, it made a tap on a visible row do nothing). Round 5's checks on f60bac8: Build 51244118537 and Household 51244130412 green; Screens 51244123982 all 64 walks, the calls and the phone timing green, but Talk's warm first frame over 1,000 ms twice (medians 1,090 and 1,166 ms; 0.24.0 had 923 and 776), so not a release round; this round's timing job tells whether 6043883 fixes it. The limit stays.
- **Round 7 (23 Dec): the start-speed work from 0.24.2, Talk-only** (talk-0242 a525832 round 5, dce207a and e421510 round 6, af23bcc round 7, f432f12's rustfmt; not TALK-05 or anything on Core 0.34.3): the kept copy as a typed `lists-kept.json` read in milliseconds, the first 40 rows first, contacts read again only where they changed and skipped when nothing did, the old `lists-cache.json` converted once on the first start, the release library built for speed (`opt-level = 3`, about 5 MB more on arm64). Why: on the Pixel 3a (5,103 contacts, 2,000 calls) 0.24.0 and 0.24.1 drew the first frame in about 990 ms, 690 of it reading the kept copy, so Screens' 1,000 ms warm limit failed on round 5 (1,090 and 1,166 ms); 0.24.2's build drew it in about 400 ms. Round 6's Screens and Household were cancelled for this. The limit stays.
- **Round 8 (23 Dec): Core pinned at** `core-0342` 0bd09f2 (what `v0.34.2` is to tag: 6043883 plus ammonia 4.2.7 in Core's lock, RUSTSEC-2026-0716, and Slint's swipe fix for sideways scrolls). Talk's own lock has no ammonia. Round 7 on 6043883 (de8127c): Build 51281234633 green; Screens 51281235529 had 53 of 64 walks green and none red when it and Household 51281240715 were cancelled for the Slint change, which touches every screen.
- **Round 9 (23 Dec): Core pinned at `v0.34.2`'s commit** 862de45 (0bd09f2 with `tools/slint.sh`'s executable bit restored; Talk runs it through `bash`, and round 8's Build log shows Slint built "with the private keyboard and the swipe fix"). Round 8 (f970ff8): Build green; Screens 63 of 64 walks, Talk's speed check (warm median 941 ms) and the reports green, but Phone's warm first frame 1,081 ms (1,159, 1,081, 771) and one walk (contacts, dark, 1/2) on a broken emulator ("bad color buffer handle", nothing drawn); Household's first walk the same (black screen from the start, adb offline at boot). The code path to the first frame was checked: nothing in the start work can hold it on a fresh install. **Fix:** coming back (the warm start), the lists are read again once the frame back is drawn (or after half a second), not alongside it.
- **Released** 24 Dec from ce9e2e5 (merged into `main` as b0c5125).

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
- **0.24.1 (Plenty Core 0.34.2's move, 22 Dec):**
  - Bluetooth names in the sound chooser: `BLUETOOTH` (up to Android 11) and `BLUETOOTH_CONNECT` are declared in Talk and Phone, not asked for; asking for Nearby devices would be a new question on screen, so it waits for a design.
  - Build and Release stay Talk's own jobs held to the shared shape (the template's guide allows it for an app that releases several apps); Screens uses Core's shared workflow with Talk's call step and speed check beside it; the app lint runs on `crates` and `android` (not `docs/designs`, whose pictures of Settings pages it would take for icons).
- **0.24.0, from the documents (21 Dec, Declan: decide by the Standard):**
  - Quick replies' defaults stay the five the app has always had ("the defaults are the ones in today's app"); the approval note's list of six was a reading of the design picture.
  - Contacts' list shows the short name (DA-02) with the whole name under it when they differ, so two people with the same first name can be told apart; the letters still follow the whole name.
  - The conversation's person button opens their contact page; for a group or a number no one has, it opens the conversation's details (People, Mute, Archive, Scheduled texts), as ⓘ did.
  - Scheduled texts stays in the conversation's ⋮ (it was on the details page) so no feature is lost.
  - Files in the + menu send a picture as a picture message; anything else says "This can't be sent by text message." and nothing is sent. Camera asks for the camera first (Android refuses the camera app otherwise).
  - Deleting a contact from its ⋮ goes to the bin with Undo, as before (no extra question).
  - A call's page shows no call lengths: Talk's call list doesn't read them yet.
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
- TALK-05 (above). Restore promises stay out of public text until the restore check (Core 0.34.1) passes.

## Test first
1. Join through the Connect app: loading bar, Got it, home; reopen a few times, never first open. Two of the four on one phone: contacts not doubled.
2. A call: the call screen and bar; the contact card's Call, Text, Email, More, Share. Pin someone with a full phone: no freeze.

## Next
0.24.0's round 2 onto Core 0.34.1's pieces (above); TALK-05's shared home; Core 0.34.1's restore check and template workflows.
