# Plenty Talk, Phone, Messages and Contacts: status

**Version 0.25.2 (beta), tidier contacts and two versions side by side: the release commit, 30 Dec 2026** (Talk 41; Phone, Messages and Contacts 39), on Plenty Core 0.35.0 (`83d2c2e`). Before it: 0.25.1, contacts you can trust and more for texts, released 29 Dec 2026 (Talk 40; Phone, Messages and Contacts 38). Every earlier release, and each round's notes: [HISTORY.md](HISTORY.md).

## 0.25.2 (release commit, branch `talk-0252` from `main` 139d4c6, on Plenty Core 0.35.0 `83d2c2e`)
Version codes: Talk 41; Phone, Messages and Contacts 39. The release note: `.github/release-note.md`.
- **The 34-second reload:** the time was the lists waiting behind an open conversation; the read itself took 215 ms with 7,665 deleted raw contacts. The read is now logged on its own ("time: lists read in N ms"). After each scan, Talk takes away Plenty's account's deleted raw contacts as the sync adapter: on the 6a one round took all 7,665 and kept all 62 live contacts. Screens' timing check adds 3,000 deleted raw contacts and fails if the warm read takes over 2,000 ms (it takes 179 to 220 ms).
- **What's new** (`crates/logic/whats-new.json`): shown once after an update, with any skipped updates, and every version from Settings › About › What's new. A release can't go without its own notes.
- **Sync clashes:** each clash is listed under Plenty Connect, and Choose a version opens the newest side by side (Keep mine, Keep theirs, Keep both).
- **At Join,** the household's defaults go onto the settings still at Use device default.
- **Checked on the 6a with the brake (30 Dec, the test household, made-up contacts):** 55 contacts deleted in another app were held. Two rounds took their raw rows away while they waited, and Keep them still brought all 55 back with the same names. 70 more were held and taken away the same way; Go ahead sent all 70 deletes, and the next round brought nothing back.
- **Next, 0.25.3:** Simple mode's moves (with Scheduled texts and Name this group given a home in Settings first), Lock the data on this phone (with no scan, no delete detection and no tidy-up while the store is locked), Undo and history for what Talk keeps in its own store, and Ring a phone and I'm OK (TALK-03, planned first).

## 0.25.3 (in progress, branch `talk-0253` from the 0.25.2 release commit 1b304b4)
- **cb192f5, Simple mode's moves:** Settings › Texts gains Scheduled texts (every scheduled text, soonest first, with the same Send now, Change and Cancel) and Group names (name or rename any group). Simple mode then hides Schedule and Name this group in a conversation's ⋮. Simple mode's PIN lock waits on Core (its lock has no "check the PIN only").
- **1f8c303, Lock the data on this phone (Core 0.35.0, C4):** in Privacy and security, on when joined, the person's choice kept; off asks first. The key is fetched before any store opens and set on every long-lived store; sealing and opening run off the screen's thread. The guard: a store with sealed things and no key gets no scan (no delete seen, nothing tidied), no write-back, and no sync round. Test: `a_locked_store_never_reads_as_everything_deleted`. On the 6a (a0bf199, test household): on by default once joined (8,781 records sealed); a cold start read every list and a round sent 0 and took nothing for deleted; Turn off asked first, then opened all 8,781; on again sealed them, and the next cold start read everything. Settings search didn't find the switch; fixed in the next commit.
- **94cfb26:** emptying the bin tidies plenty-store's change history to Core's 7 days.
- **Waiting for a decision:** undo for bulk changes in Android's lists (contacts, calls, texts), proposed in the inbox (`4-Apps/Talk/20261230 Talk undo and history proposal 1.0.0.md`); TALK-03's plan is there too (`20261230 Talk TALK-03 Ring a phone and I'm OK plan 1.0.0.md`). Nothing of either is built yet.

## 0.25.1 (release commit, branch `talk-0251` from `main` 693b36f, on Plenty Core 0.35.0 `83d2c2e`)
Version codes: Talk 40; Phone, Messages and Contacts 38. The release note: `.github/release-note.md`.
- **Onto Plenty Core 0.35.0 (push A):** the brake on mass deletes under Waiting for you on the Plenty Connect page, with Core's red question, Go ahead or Keep them (Keep them brings them back into Android's lists and out of the recycle bin; the status line never asks a question); both of Talk's sync sources count, keep back and write back as Core's store does. Leave the server asks Leave and keep my data or Leave and delete my data (asked again, "Are you sure?"), and a server that says no keeps the phone joined with its words. Why a text or picture message didn't go or come, in Core's words for Android's code (`why_not_sent`, `MmsDownloaded`); Android's emergency numbers for the SIM and its last emergency call (`telecom::emergency_numbers`, `last_emergency_call`); no `skip_log`. Words the speech model isn't sure of are never shown. Nearby devices asks through `permission::open_or_ask`; instant sync, Only on Wi-Fi and Only while charging are Core's switches; room under the round + on the lists (`room-under-action`); an address opens in Plenty Maps when it's there, else Android's choice (`apps::hand_to`); a new backup or folder password is at least 8 characters.
- Carried from the first 0.25.1 branch (012a710, merged in): voicemail wordings as data built into the app, with no fetch (TALK-06); "English only" for Turn into words (TALK-07); the link previews choice, tap to load by default; the contacts store move's plan, `move_now`, `shown` and "Bring in contacts from other apps" (off by default, a switch for each app or account and an all on / all off).
- Fixed: rustfmt in `store_move.rs`. A conversation opens at its newest message and stays there as one comes or is sent (`conv-to-end`).
- The texting features check (inbox, `4-Apps/Talk/20261228 Talk texting features check 1.0.0.md`), its build-now jobs, all on by default: React (the words iPhones and Google Messages show as a reaction), Reply to this (a quote line above the words), Star a text, Remind me about this (a notification that opens the conversation), Details, drafts kept in the encrypted store, the character counter near the end of a text, a few emoji alone shown big, several pictures in one message (up to 10), send a contact as a card, a group's name on this phone, group texts as one picture message to everyone (with that off, a text to each person), the Starred, Pictures, Links and Dates chips (from a day, up to a day, or between two) with search through every text, and Settings › Texts › Order of conversations.
- Declan's 9a faults: contacts go into Android in parts of at most 100 operations (Android took no more than 500 without yield points), the same row once, and Plenty's mark in the first part. The card names the contacts that wait in plain words, with Android's words in the log only. "Bring back contacts" is gone from Settings › Plenty Connect: bringing back is only in the recycle bin, and more than one asks first. Disconnect this app and Leave the server ask first. Contacts deleted in another app wait in the recycle bin (once, only when the bin is on) and come back as themselves, under their Plenty id with the mark; a raw contact Android has as deleted is taken away as the sync adapter and the contact made fresh. The server's held deletes are said plainly ("4,000 deletes are waiting on your server. Nothing has been removed") until Core 0.35.0's brake brings Go ahead and Keep.
- Waiting on Core: voice messages (no audio encoder), choosing the SIM for texts (Core's SIM has no subscription id) and chat bubbles (Core's notifications have no bubble).
- Next (0.25.2, push B): clash compare, undo and history, the privacy pages and `at_join`, accessibility's simple moves, What's new, the data lock, the store move's run and sync relink, TALK-03 (without Connect 0.36.1's parts). My card is in 0.25.2.

## What 0.25.0 brought
Each round's detail: [HISTORY.md](HISTORY.md), "0.25.0's rounds".
- **Onto Core 0.34.9:** Core's App lock over everything (the call screen never covered); one sync, deletes everywhere; home and away addresses; lived-in pictures; the bin as Core's lazy list with select mode; `fill_connect_live` (Core fixed its redraw loop, so Talk's `BUILDING_CONNECT` guard is gone).
- **Declan's phone findings:** an unanswered outgoing call is never missed; pinned people scroll with the list; no more doubled contacts (Plenty's mark on every raw contact); the contacts card says Allow or Try again, and "Adding N contacts…" while it works; Empty bin in the background.
- **Safety:** emergency numbers can't be blocked, and every call rings for 24 hours after one (TALK-08); text back only where it's safe (TALK-05).
- **Sync:** two phones no longer send each other everything (`sync::same_here`).
- **Texts:** only RESULT_OK counts as sent, every part of a long text; a delivery report or a later OK takes back "Not sent". Delivery reports are on by default (Declan, 27 Dec; the switch stays in Settings › Texts). Sending…, Sent or Delivered under the newest sent text; "Not sent · Tap to try again" in red under every failed one. A picture message not downloaded is the app's own card (Download, Downloading…, why it failed and Try again), fetched with its own SIM. The texts' own log (`texts-log.txt`, codes, SIM and reasons only) goes into Send feedback's details. Core 0.35.0 adds `mms_downloaded`'s code and HTTP status.
- **Still with Core:** the family warning card on settings pages (Talk's card is a section until then).

## What it does now
Calls, texts and contacts in one app (Talk), or apart (Phone, Messages, Contacts), from one Rust codebase on Plenty Core. Contacts, calls and texts stay in Android's own lists; Plenty Connect, a paired device or a folder keep them in step. Everything 0.20.4 had is here.

## Carry list (`20261224 Carry to every app 1.0.0.md`)
- Done before 0.25.0: 1–32, 34, 36–46 (most from Talk's own rounds), 48–57 (the new look), 74 (Why no RCS?), 77, 79, 81, 83–89.
- Done here: 90 (`in_use`), 91 (no deletes switch), 92 (Core's App lock, the call screen held), 93 (no phone numbers in public pictures).
- Not relevant: 60–62 (Connect's server and app), 75 (no scrolling popup of Talk's own), 76 (no icon files of its own), 80 (no ⓘ of its own), 82 (three tabs at most, no More).
- Step 2 (bundle 3, on Core 0.35.0): 58, 59, 63, 68, 70–73. Later bundles: 64, 69 (4), 65 (5). Followed as rules: 66, 67, 78.
- Still to do: 33 and 35 (Core's `app-household.yml` is one 240-minute job; Talk keeps its own Household in twelve shards until Core's is sharded).

## Decisions made for Declan
- **0.25.0:** bringing back what an older version kept off this phone shows only while there's some, one row per kind, with how many.
- **0.25.0:** the lived-in pictures are the four apps' tabs. A conversation (its top bar shows the number under the name), a contact's card and the dial pad show numbers, so they're left out of the public set.
- **0.25.0:** the made-up numbers are ACMA's numbers kept for films and books (0491 570 006, 110, 156 to 159, 313 and 737), so the lived-in set has eight people.
- Earlier decisions: [HISTORY.md](HISTORY.md), "Decisions made for Declan".

## Held
- Nothing held: the restore check passed on 0.25.0's release head.

## Test first
1. App lock on, Lock again after 30 s: leave for a minute, come back: the PIN pad is up and nothing under it is read by TalkBack. A call while locked: the call screen, never the PIN pad; after the call the PIN pad.
2. Delete a contact on one joined phone: it's gone on the other after a sync. Settings › Plenty Connect has no deletes switch.

## Next
- Step 2: instant sync, Undo and single-item restore (T17), sync clashes, What's new, sync settings, the phone lock, Accessibility and Simple mode, the F-series pages, household defaults and "Use device default", on Core 0.35.0.
