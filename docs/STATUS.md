# Plenty Talk, Phone, Messages and Contacts: status

**Version 0.24.0 (beta), the approved redesign, released 23 Dec 2026** (tag `v0.24.0`, `main` 9269db7; Talk 29; Phone, Messages and Contacts 27), on Plenty Core 0.34.1 (`v0.34.1`, ee91a1b). Release run 51197251841 green; all 12 APKs on the family key `1a5e1a45…d83b` (checked on the downloads). Update test on the Pixel 3a: Talk, Phone and Messages 0.23.0 → 0.24.0 in place (arm64), Talk opens (first frame 217 ms) with its settings kept, tabs switch (14 ms), no crash. Before it: 0.23.1 (21 Dec 2026, tag `v0.23.1`, `main` dd054b2).

## 0.24.0 (Declan's approved design: DA-01 to DA-06, DB-01 to DB-07, feedback TF, TD, TH)
- Names in lists by nickname or first name (a setting); pinned people on every tab through Android's starred flag, with a hold menu.
- Messages: unread first, bold, with a count badge; All, Unread and Read chips; a preview setting. A conversation: quick replies (up to 10, can be turned off), call, the person and Core's ⋮ in the top bar, + for photos, camera, files.
- A call's page and a contact's page: Core's HeaderCard, then grouped cards. Hold menus on call, conversation and contact rows (Core's PeopleRow).
- Core 0.34.1's call bar band at the top (green, orange while muted), the sound chooser (phone, speaker, Bluetooth, headset), Silence on a waiting call.
- Talk answers Core's shared Settings rows: Lock the sync files (backup password, own password, none), the password box's empty OK, Back up now with no folder.
- Checks on bb046bf (the same files as this release, but for this STATUS and the release note): Build 51159843537, Screens 51159845204 (27 of 27, the call and timing jobs included), Household 51159850922. Pixel 3a click-through on 22 Dec (four faults, fixed in round 3; holds checked after round 4).
- Full round-by-round notes: the inbox's `4-Apps/Talk/20261221 Talk 0.24.0 progress 1.0.0.md` and this file's history on `talk-0240`.

## What it does
Calls, texts and contacts in one app (Talk), or apart (Phone, Messages, Contacts), from one Rust codebase. Contacts, calls and texts stay in Android's own lists; Plenty Connect, a paired device or a folder keep them in step.

## Decisions made for Declan
- 0.24.0: quick reply defaults stay the five from before; Contacts shows the short name with the whole name under it; the person button opens the conversation's details for groups and strangers; Scheduled texts is in the ⋮; Files sends pictures only; Camera asks for the camera first; Delete contact keeps the bin and Undo; no call lengths on a call's page yet; an empty password box's OK closes it and says why (Core's dialog can't turn OK off).
- TALK-05 held (one home app for all four's stores needs Core work). Colours and call notes stay on the phone until then.
- Another phone's records come back under `from_<device>_<id>` ids; doubles made before 0.23.0 aren't merged by themselves.
- The lists are kept for the next start in the app's own private folder; Screens' timing data is made up by the debug build only.

## Held
- TALK-05 (above). Restore promises stay out of public text until the restore check passes.

## Next
0.24.1 (branch `talk-0241`): Plenty Core 0.34.2 (rusqlite 0.41, backup off, permissions list, cargo deny, signing in its own job with the `plenty-release` environment). Waits for Core's `v0.34.2`.
