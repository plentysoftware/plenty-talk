# Plenty Talk, Phone, Messages and Contacts: status

## Version

0.20.1 (beta), December 2026, all four apps together. Shared code: plenty-apps 807f0c0.

## What it does now

Calls, texts and contacts in one app (Talk) and as separate Phone, Messages and Contacts apps. Plenty Connect and phone-to-phone sync for contacts, groups, call history and texts. Call notes travel with calls.

## In 0.20.1

- Call notes survive Move to a new phone: a note is matched to a call by its time and number (`CallExtras.plan` / `refresh`), not only by the old phone's call id. Old one-entry notes are made into one per call at start.
- The Plenty Connect page names a contact, call or text the server didn't keep and says why, plus how many more (`TalkSync.summary`).
- Muted conversations, message sounds and `remember_sim_*` are `phoneOnly`.
- Shared code 807f0c0; Build, Screens (six variants) and Household run on `p3-*` branches.

## Held (waiting for Declan's go)

- Nothing.

## Known issues

- A note whose call isn't on the new phone yet waits (kept, not shown) until the call turns up.
- Two calls at the same moment with an old note that doesn't know its number: the note isn't guessed.

## Click-test first

- Move to a new phone with a few call notes; open Recents there (notes on the right calls).
- Leave and rejoin Plenty Connect (Talk), then check Sync shows a clear message when the server keeps something back.
- Muted conversation and message sound after Move: still this phone's own.

## For the Plenty Connect chat

- `FamilyContacts.sync` (shared code) still ignores per-record server reasons; Talk's Family group changes show no reason.
- Settings files can't mark Fossify's per-number SIM keys as this phone's from outside: Talk uses `phoneOnly(MAIN_FILE, "remember_sim_*")`; consider adding `remember_sim_` to the shared this-phone rules.
