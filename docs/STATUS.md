# Plenty Talk, Phone, Messages and Contacts: status

**Version 0.23.1 (beta), a fix update, released 21 Dec 2026** (tag `v0.23.1`, `main` dd054b2; Talk 28; Phone, Messages and Contacts 26), on Plenty Core 0.34.0. Release run 50786326728 green; every APK on the family key `1a5e1a45…d83b` (checked again on the arm64 downloads); F-Droid lists 0.23.1 for all four (plenty-fdroid repo.yml 50790301012). Before it: 0.23.0 (21 Dec 2026, tag `v0.23.0`, `main` 61df794; every APK on the family key `1a5e1a45…d83b`).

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
0.24.0, the approved redesign; TALK-05's shared home; Core 0.34.1's restore check and template workflows.
