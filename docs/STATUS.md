# Plenty Talk, Phone, Messages and Contacts: status

**Version 0.24.9 (beta), the new look begins, released 26 Dec 2026** (tag `v0.24.9`, `main` 7cd0fa8; Talk 38; Phone, Messages and Contacts 36), on Plenty Core 0.34.8 (`c192a27`). Every earlier release, and each round's notes: [HISTORY.md](HISTORY.md).

## 0.25.0 (in progress, branch `talk-0250` from `main` 7cd0fa8, on Plenty Core 0.34.9 `9786240`, core-0349): the foundations
Bundle 3 of the work plan after the redesign. Version codes: Talk 39; Phone, Messages and Contacts 37.
- **Step 1, onto Core 0.34.9** (Core's "What each app must do"):
  - **App lock is Core's, over everything:** `PlentyLockHost` is exported from `app.slint`; Talk's own `LockScreen` and its 20 `lock-*` properties and callbacks are gone. Nothing under the lock is drawn, tapped or read by a screen reader (Carry 92).
  - **The call screen is never covered:** `plenty_ui::lock::hold(true)` as it opens, `hold(false)` as it closes (the window's `changed screen` and `refresh_calls`). A lock already up when a call comes steps aside and is up again as the call screen closes.
  - **One sync, deletes everywhere** (Carry 91): no "Deleting here also deletes on Plenty Connect" switches. A delete in Talk or in another app reaches Plenty Connect and every device. What 0.24.6 to 0.24.9 kept off this phone stays off, with "Bring back contacts / calls / texts" on Settings › Plenty Connect only while there are some.
  - **Home and away addresses** (Carry 90): `settings::Connect.in_use` from the client's `last_worked()`, so Settings › Plenty Connect says which address is in use. Talk had no address labels of its own.
  - **Lived-in pictures:** Screens' new `lived` job gives each app 8 made-up people with names, 14 calls and 16 texts (`seed:lived`, debug builds only), then pictures each tab (`tools/screens_lived.py`, published as `screens-<branch>-<app>-lived`). A picture whose screen shows a phone number is held back and fails the check (Carry 93).
- **Round 2, Declan's phone findings:**
  - **Needs you:** an outgoing call that wasn't answered (cancelled while ringing, no answer, declined at the other end, either SIM) is never a missed call. `talk::calls::needs_you` now notes every number as seen before skipping a nameless call, and matches numbers as the same (`numbers::same`, +61 and 0 forms). Recents rows say the call's kind ("No answer"), never the number.
  - **Pinned people scroll with the list** in all three tabs (`TabHead` is the first row of each list). Screens' lived job checks the pinned row is gone after scrolling down.
  - **Contacts doubling:** Android changes a contact's id when it joins, splits or syncs it. Talk linked by that id, so each change from Plenty Connect made the contact again. Now every raw contact Talk writes carries Plenty's mark (a data row, `vnd.org.plentysoftware.talk.link`, with the record's id). Talk finds it by the mark first, a link Android moved is matched again by what it is, and doubles with the mark are taken away. Unmarked contacts (Declan's own, Google's) are never touched.
  - **Contacts waiting:** the words blamed the permission for any refused write, even with Contacts allowed. Now the card at the top of Settings › Plenty Connect says Allow (asks Android, or App info) or, with the permission held, Try again. Either way, "10 contacts added" once they're in.
  - **Empty bin** runs off the screen's thread through `run_bulk`, 400 at a time, with "Deleting N of M…".
- **On Core `9786240`** (CHANGES 0.34.9, items 5 to 8):
  - the bin is Core's lazy list with select mode (hold or ⋮ › Select, Select all, Bring back, Delete for good), counted in Back's depth; Empty bin and Delete for good ask with `bin::empty_sure(n)` and run through `run_bulk` 400 at a time;
  - contact writes use `rows::batch_why`, and the card shows Android's own words; the permission is named only when it's missing;
  - Settings › Plenty Connect is built with `fill_connect_live` and drawn again when the app comes back;
  - contacts Talk makes from Plenty Connect go under the Plenty account (`accounts::ensure_plenty_account`); Declan's own contacts stay where they are.
- **Round 4, safety from the outside reviews (Declan-approved):**
  - **TALK-08, emergency calls:** 000, 112, 106 and 911 (and the SIM's own list once Core 0.35.0 reads it; `sim_emergency()` is a stub) are refused at every block path. For 24 hours after any call to or from one, the screening answer lets every call ring, hidden numbers included (`talk_logic::emergency`; the time is kept in a local file, `emergency-call`, never synced; a call made from the lock screen's dialler is found in the call log). Rejected calls always go in the call log. Blocked numbers says so plainly. Android's own block list is lifted only for the carrier's time after an emergency call; that's with Core.
  - **TALK-05, text back:** no Text for hidden, international or scam-flagged numbers (call details, call row menu, missed-call notice); the first text back says it goes to the number shown, which may not be who rang.
- **Round 7, found on the two-phone check (27 Dec):** two phones sent each other every contact, call and text on every sync (6,677 things each way, every round, since 0.20.4's records): each read back its own contact account (`source`), conversation number (`thread`) or cached call name (`name`) and counted it as a change. `sync::same_here` leaves those out when `scan` and `incoming` compare (a contact made private or not is still a change).
  - The contacts card says "Adding N contacts…" while Allow or Try again adds them (`pages::adding_section`, android.rs `ADDING`), never the last try's "couldn't be added". Nothing changes on the server; a 0.24.9 phone still echoes once per change, and a 0.25.0 phone takes nothing from that echo, so it settles.
- **Round 8, Declan's 9a (27 Dec): picture messages, "Not sent", the line under a text** (`talk_logic::sent`, tested): a text went when every part's answer is RESULT_OK (-1) or RESULT_ERROR_NONE (0) (Core's `ok` counted only -1); a delivery report that says it arrived, or a later OK, takes back a "Not sent". The newest sent text says Sending…, Sent or Delivered (only from a real report), and every failed one says "Not sent · Tap to try again" in red with the alert icon (`status-tapped` sends it again, `resend_text`). A picture message not downloaded is a centred card (photos icon, Download; warning icon and why, Try again), never a bubble; the tap asks with the notice's SIM (it asked with -1) and shows Downloading…, or why it couldn't start. Why a download failed is kept in `mms-failed` by transaction id. Every download asked for (SIM, started), its answer (code, HTTP) and the reason, and every sent answer's code, go into the texts' own log (`sent::LOG_FILE`, the last 60 lines, no numbers or words), added to Send feedback's details: the 9a is never plugged in. Core 0.35.0 adds `code` and `http` to `mms_downloaded`; until then a failed download says "Android couldn't download it".
- **Still with Core:** the family warning card on settings pages (Talk's card is a section until then).
- **Step 2** (bundle 3's Talk features on Core 0.35.0): planned, waiting for Core 0.35.0's pieces.

## What it does now
Calls, texts and contacts in one app (Talk), or apart (Phone, Messages, Contacts), from one Rust codebase on Plenty Core. Contacts, calls and texts stay in Android's own lists; Plenty Connect, a paired device or a folder keep them in step. Everything 0.20.4 had is here.

## Carry list (`20261224 Carry to every app 1.0.0.md`)
- Done before 0.25.0: 1–32, 34, 36–46 (most from Talk's own rounds), 48–57 (the new look), 74 (Why no RCS?), 77, 79, 81, 83–89.
- Done here: 90 (`in_use`), 91 (no deletes switch), 92 (Core's App lock, the call screen held), 93 (no phone numbers in public pictures).
- Not relevant: 60–62 (Connect's server and app), 75 (no scrolling popup of Talk's own), 76 (no icon files of its own), 80 (no ⓘ of its own), 82 (three tabs at most, no More).
- Step 2 (bundle 3, on Core 0.35.0): 58, 59, 63, 68, 70–73. Later bundles: 64, 69 (4), 65 (5). Followed as rules: 66, 67, 78.
- Still to do: 33 and 35 (Core's `app-household.yml` is one 240-minute job; Talk keeps its own Household in four shards until Core's is sharded).

## Decisions made for Declan
- **0.25.0:** bringing back what an older version kept off this phone shows only while there's some, one row per kind, with how many.
- **0.25.0:** the lived-in pictures are the four apps' tabs. A conversation (its top bar shows the number under the name), a contact's card and the dial pad show numbers, so they're left out of the public set.
- **0.25.0:** the made-up numbers are ACMA's numbers kept for films and books (0491 570 006, 110, 156 to 159, 313 and 737), so the lived-in set has eight people.
- Earlier decisions: [HISTORY.md](HISTORY.md), "Decisions made for Declan".

## Held
- Restore promises stay out of public text until the restore check passes on this version.

## Test first
1. App lock on, Lock again after 30 s: leave for a minute, come back: the PIN pad is up and nothing under it is read by TalkBack. A call while locked: the call screen, never the PIN pad; after the call the PIN pad.
2. Delete a contact on one joined phone: it's gone on the other after a sync. Settings › Plenty Connect has no deletes switch.

## Next
- Step 2: instant sync, Undo and single-item restore (T17), sync clashes, What's new, sync settings, the phone lock, Accessibility and Simple mode, the F-series pages, household defaults and "Use device default", on Core 0.35.0.
