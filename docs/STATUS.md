# Plenty Talk, Phone, Messages and Contacts: status

**Version 0.25.6 (in progress, branch `talk-0256` from the 0.25.5 release commit 9784bba), on Plenty Core 0.35.2 (`0f766ae`):** bundle 5, calls, contacts and widgets. Before it: 0.25.5, voice messages, reactions and a look for each person (Talk 44; Phone, Messages and Contacts 42). Every earlier release, and each round's notes: [HISTORY.md](HISTORY.md).

## What it does now
Calls, texts and contacts in one app (Talk), or apart (Phone, Messages, Contacts), from one Rust codebase on Plenty Core. Contacts, calls and texts stay in Android's own lists; Plenty Connect, a paired device or a folder keep them in step. Everything 0.20.4 had is here.

## 0.25.6, step 1: onto Plenty Core 0.35.2 (CHANGES, "For app makers moving to 0.35.2")
- The submodule and the shared Restore and Screens workflows pinned to `0f766ae`.
- rusqlite 0.43 with Core's features (`bundled-sqlcipher-vendored-openssl`, `fallible_uint`), so SQLite is linked once; SQLCipher opens 0.20.4's plain Room files as before. `deny.toml` allows `sqlcipher-src` (SQLite's blessing and LibTomCrypt's WTFPL).
- The whole store is encrypted while Lock the data on this phone is on. Talk already gives every store the data key as it opens (`kept::open_store`), and asks for the key before the first read when the lock is on or anything is sealed (`ensure_data_key`); a store it can't count counts as locked.
- Every `notify::Notice` and `alarm::Ring` already ends with `..Default::default()`.
- This file is 40 lines at most (app-lint); the rest is in HISTORY.md.

## 0.25.6, still to come (approved 31 Dec, in this order)
1. My card (T24), Send my settings (C14), widgets, tiles and shortcuts (C6, N2, T29), call and text statistics (T26).
2. Call back later (T9), birthdays that help (X12), important dates and gift ideas (T25), contact cleanup (T16), bringing in from other apps (T19), blocking by prefix and country (T28), "Who's calling?" texts (T20), saved phone menus (T13).
3. Scanning a business card or a sign (T18), once its size is reported.

## Waiting on others
- Plenty Core 0.35.3: swipe rows (T5), link previews' fetcher (T3), chat bubbles (T6), flip to silence and pocket mode (T15), announcing who's calling on the ring stream (T14).
- Plenty Core 0.35.4: where a number is from, for every country (T12).
- Plenty Connect 0.36.3: family on their contact card (X7, a household My card) and card links (K16, contacts in public links). Each shows only when the server's hello lists it.

## Held
- 0.25.5: picture and group messages still go from the phone's choice of SIM. Pinch (T27) is for Declan to try by hand.

## Carry list
- Still to do: 33 and 35 (Core's `app-household.yml` is one long job; Talk keeps its own Household in twelve shards).

## Decisions made for Declan
- All of them: [HISTORY.md](HISTORY.md), "Decisions made for Declan".
