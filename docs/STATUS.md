# Plenty Talk, Phone, Messages and Contacts: status

**Version 0.23.0 (beta), not released yet.** Branch `ui-0230`. Version codes: Talk 27; Phone, Messages and Contacts 25 (×10 + 1, 2, 3 per processor). Last release: 0.22.0 (19 Dec 2026, tag `v0.22.0`).

## What it does now
Calls, texts and contacts in one app (Talk), or apart (Phone, Messages, Contacts), all from one Rust codebase on Plenty Core 0.34.0. Contacts, calls and texts stay in Android's own lists; Plenty Connect, a paired device or a folder keep them in step. Everything 0.20.4 had is here (feature list: git history of this file, 0.22.0).

## Recent (0.23.0, UI round)
- Kept state merged field by field on save (TALK-01); a joined app is past first open.
- Same contact, call or text linked, not made twice; only the first joined of the four writes Android's stores (TALK-04).
- Core 0.34.0's round, door, schedule, join runner and honest status (TALK-02, 03, 06, 07, 18); a replaced phone gets contacts back (decision 8).
- Contact card quick actions and Share in the top bar (TALK-12); words for screen readers (TALK-13); version from the build (TALK-16); sync problems logged in words (TALK-08).
- Old Kotlin code removed; release actions pinned by commit; GPL-3.0-or-later.

## Decisions made for Declan
- **TALK-05 held (coordinator, 20 Dec; Declan may override).** One home app holding every store for all four needs a Core "Talk family store" provider (store, bin, extras, join, owned by the home app) and a takeover pass: about 2 days of Core work and a Talk round. sharedUserId would break updates. For 0.23.0, only the first joined of Talk, Contacts, Phone, Messages sends and writes Android's shared stores; each app keeps its own bin, extras and settings.
- **Colours and call notes from the other three wait for TALK-05 (coordinator, 20 Dec).** Only the first joined of the four sends Android's contacts, calls and texts; the others send their own private contacts. Colours and call notes set in Contacts, Phone or Messages on Android's contacts and calls stay on that phone. An overlay collection needs a new server collection and TALK-05's rule for whose colour wins (1 to 1.5 days plus a server release).
- Another phone's records come back under `from_<device>_<id>` ids, so they can never be written over this phone's rows; matched by name and numbers first.
- Doubles made before 0.23.0 are not merged by themselves (Find duplicates does it, the person choosing).

## Held
- TALK-09, 10, 11 (call screens, round dial keys, people row): wait for Core's `core-0340-people`.
- TALK-05 (above). Restore promises stay out of public text until the restore check (Core 0.34.1) passes.

## Test first
1. Fresh install, join through the Connect app: loading bar, Got it, home; reopen several times, never first open.
2. Two of the four joined on one phone: contacts not doubled; only the first writes.
3. Contact card: Call, Text, Email, More, Share.

## Next
Pin `v0.34.0`; wire Core's people pieces; phone checks on the Pixel 3a; hand back the green commit.
