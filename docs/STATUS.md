# Plenty Talk, Phone, Messages and Contacts: status

**Version 0.25.7 (beta), I'm OK, your own phones and while the phone rings: the release commit, 2 Jan 2027** (Talk 46; Phone, Messages and Contacts 44; branch `talk-0257` from 0faf35a), on Plenty Core 0.35.3 (`bfa810c`). Before it: 0.25.6, calls, contacts and widgets (Talk 45; Phone, Messages and Contacts 43). Every earlier release, and each round's notes: [HISTORY.md](HISTORY.md).

## What it does now
Calls, texts and contacts in one app (Talk), or apart (Phone, Messages, Contacts), from one Rust codebase on Plenty Core. Contacts, calls and texts stay in Android's own lists; Plenty Connect, a paired device or a folder keep them in step. Everything 0.20.4 had is here.

## 0.25.7 (approved 1 to 2 Jan; Plenty Connect 0.36.4 to 0.36.6's docs/api.md)
- **A ring from my own phone (K10):** a ring whose `from` is this phone's own person needs no allow list; "You rang this phone from another of your phones", kept in the ring list, held during a call.
- **`ok-missed`:** "<name> hasn't answered their I'm OK check by <time>", its own notice; Call and Text open Talk when the name is a saved contact, else a tap opens Talk.
- **The daily I'm OK check (X13, off; `talk_logic::ok_check`):** Plenty Connect's one check per person (GET and PUT `/api/v1/mine/ok-check`, POST `/ok`), so either app's change or answer counts. Every change and answer carries the phone's zone. A prompt 2 hours before the check-by time, a reminder 1 hour before while unanswered (planned quietly; when due, the server is asked first, 5 s at most, and unreachable shows it); one due while the phone was off still shows before the check-by time. Answered only unlocked, with Talk in front.
- **`?can=`:** every household-messages GET says `ring-self,ok-missed`, and `ok-check` only while Talk can show the check's notices (notifications on, its channel not blocked, exact alarms allowed); otherwise the Plenty Connect app asks.
- **While the phone rings (Plenty Core 0.35.3; `talk_logic::ringing`, all off):** Announce who's calling (T14, `speech::speak_over_ring`, once a call, with headphones only or always; never a silenced or blocked call, never a number's digits); Flip to silence and Pocket mode (T15, `telecom::ringing_moves`, told at start, on change and on an emergency call; flip waits out the emergency day). Settings › Calls and dial pad.
- **The New text tile (C6):** Android is asked for either tile (`widget::request_tile_named`, `NewTextTile` for Talk's second).
- **Core 0.35.3:** the submodule and the shared Restore and Screens workflows pinned to `bfa810c`; nothing else to change (CHANGES, "For app makers moving to 0.35.3"). ammonia isn't in Talk's dependencies (it comes with `plenty-links`), so RUSTSEC-2026-0756 doesn't reach Talk.

## Waiting on others
- Plenty Core: swipe rows (T5), link previews (T3, `net::preview_in_background` is in 0.35.3) and chat bubbles (T6) come in a later Talk.
- Plenty Core 0.35.4: where a number is from, for every country (T12).

## Held
- 0.25.5: picture and group messages still go from the phone's choice of SIM. Pinch (T27) is for Declan to try by hand.

## Carry list
- Still to do: 33 and 35 (Core's `app-household.yml` is one long job; Talk keeps its own Household in twelve shards).

## Decisions made for Declan
- All of them: [HISTORY.md](HISTORY.md), "Decisions made for Declan".
- 0.25.7: the reminder takes the prompt's notice; a missed notice without a saved contact has no buttons; contacts match by full name, or by first name when only one contact has it; Announce reads no digits.
