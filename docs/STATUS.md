# Plenty Talk, Phone, Messages and Contacts: status

**Version 0.24.9 (beta), the new look begins, released 26 Dec 2026** (tag `v0.24.9`, `main` 7cd0fa8; Talk 38; Phone, Messages and Contacts 36), on Plenty Core 0.34.8 (`c192a27`). Every earlier release, and each round's notes: [HISTORY.md](HISTORY.md).

## 0.25.0 (in progress, branch `talk-0250` from `main` 7cd0fa8, on Plenty Core 0.34.9 `fdb7d4f`, core-0349): the foundations
Bundle 3 of the work plan after the redesign. Version codes: Talk 39; Phone, Messages and Contacts 37.
- **Step 1, onto Core 0.34.9** (Core's "What each app must do"):
  - **App lock is Core's, over everything:** `PlentyLockHost` is exported from `app.slint`; Talk's own `LockScreen` and its 20 `lock-*` properties and callbacks are gone. Nothing under the lock is drawn, tapped or read by a screen reader (Carry 92).
  - **The call screen is never covered:** `plenty_ui::lock::hold(true)` as it opens, `hold(false)` as it closes (the window's `changed screen` and `refresh_calls`). A lock already up when a call comes steps aside and is up again as the call screen closes.
  - **One sync, deletes everywhere** (Carry 91): no "Deleting here also deletes on Plenty Connect" switches. A delete in Talk or in another app reaches Plenty Connect and every device. What 0.24.6 to 0.24.9 kept off this phone stays off, with "Bring back contacts / calls / texts" on Settings › Plenty Connect only while there are some.
  - **Home and away addresses** (Carry 90): `settings::Connect.in_use` from the client's `last_worked()`, so Settings › Plenty Connect says which address is in use. Talk had no address labels of its own.
  - **Lived-in pictures:** Screens' new `lived` job gives each app 12 made-up people with names, 14 calls and 16 texts (`seed:lived`, debug builds only), then pictures each tab (`tools/screens_lived.py`, published as `screens-<branch>-<app>-lived`). A picture whose screen shows a phone number is held back and fails the check (Carry 93).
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
- **0.25.0:** the made-up numbers are from ACMA's list of numbers kept for films and books (0491 570 006, 110, 156 to 159, 313, 737; 0491 571 266, 491, 804; 0491 572 549).
- Earlier decisions: [HISTORY.md](HISTORY.md), "Decisions made for Declan".

## Held
- Restore promises stay out of public text until the restore check passes on this version.

## Test first
1. App lock on, Lock again after 30 s: leave for a minute, come back: the PIN pad is up and nothing under it is read by TalkBack. A call while locked: the call screen, never the PIN pad; after the call the PIN pad.
2. Delete a contact on one joined phone: it's gone on the other after a sync. Settings › Plenty Connect has no deletes switch.

## Next
- Step 2: instant sync, Undo and single-item restore (T17), sync clashes, What's new, sync settings, the phone lock, Accessibility and Simple mode, the F-series pages, household defaults and "Use device default", on Core 0.35.0.
