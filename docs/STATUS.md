# Plenty Talk, Phone, Messages and Contacts: status

**Version 0.23.0 (beta), released 21 Dec 2026** (tag `v0.23.0`, `main` 61df794, Release run 50727848611; every APK on the family key `1a5e1a45…d83b`), on Plenty Core 0.34.0. Version codes: Talk 27; Phone, Messages and Contacts 25 (×10 + 1, 2, 3 per processor). Before it: 0.22.0 (19 Dec 2026).

## What it does now
Calls, texts and contacts in one app (Talk), or apart (Phone, Messages, Contacts), from one Rust codebase. Contacts, calls and texts stay in Android's own lists; Plenty Connect, a paired device or a folder keep them in step. Everything 0.20.4 had is here (feature list: this file's history, 0.22.0).

## Recent (0.23.0, UI round)
- Joining, syncing and status are Plenty Core 0.34.0's: the join page with its loading bar until your things are down, then Got it; one sync every 15 minutes; Sync now that tells the truth; all four joinable through each other.
- The kept state is merged field by field (Talk no longer forgets it joined); a joined app never shows first open.
- No doubles: the same contact, call or text is linked, not made twice; only the first joined of the four writes Android's stores; the others sync their own private contacts.
- Delete safety: a contact whose id moved elsewhere is moved, never deleted; a delete never takes what this phone's own record holds; a mass delete waits for Remove or Keep.
- The family look: Core's people row, round dial keys, the one call screen, the call bar under the top bar, round quick actions on the contact card, top-bar actions by kind.
- Allow contacts when the permission is missing; an unknown caller's number once; the call notification quiet over Talk's own call screen.
- Screens' call step (emulator only): a made-up call pictures the call screen ringing, on a call and the call bar.
- Old Kotlin code removed; release actions pinned by commit; GPL-3.0-or-later; the version read from the build.

## Decisions made for Declan
- **TALK-05 held (coordinator, 20 Dec; Declan may override).** One home app holding every store for all four needs a Core "Talk family store" provider and a takeover pass (about 2 days of Core work and a Talk round). For now each app keeps its own bin, extras and settings.
- **Colours and call notes** set in Contacts, Phone or Messages on Android's contacts and calls stay on that phone until TALK-05 (an overlay needs a new server collection).
- Another phone's records come back under `from_<device>_<id>` ids, so they can never be written over this phone's rows.
- Doubles made before 0.23.0 aren't merged by themselves (Find duplicates, the person choosing).

## Held
- TALK-05 (above). Restore promises stay out of public text until the restore check (Core 0.34.1) passes.

## Test first
1. Join through the Connect app: loading bar, Got it, home; reopen a few times, never first open.
2. Two of the four on one phone: contacts not doubled.
3. A call: the call screen and bar; the contact card's Call, Text, Email, More, Share.

## Next
TALK-05's shared home; Core 0.34.1's restore check and template workflows.
