# Plenty Talk, Phone, Messages and Contacts: status

**Version 0.25.6 (beta), calls, contacts and widgets: the release commit, 31 Dec 2026** (Talk 45; Phone, Messages and Contacts 43; branch `talk-0256` from 9784bba), on Plenty Core 0.35.2 (`0f766ae`). Before it: 0.25.5, voice messages, reactions and a look for each person (Talk 44; Phone, Messages and Contacts 42). Every earlier release, and each round's notes: [HISTORY.md](HISTORY.md).

## What it does now
Calls, texts and contacts in one app (Talk), or apart (Phone, Messages, Contacts), from one Rust codebase on Plenty Core. Contacts, calls and texts stay in Android's own lists; Plenty Connect, a paired device or a folder keep them in step. Everything 0.20.4 had is here.

## 0.25.6, step 1: onto Plenty Core 0.35.2 (CHANGES, "For app makers moving to 0.35.2")
- The submodule and the shared Restore and Screens workflows pinned to `0f766ae`.
- rusqlite 0.43 with Core's features (`bundled-sqlcipher-vendored-openssl`, `fallible_uint`), so SQLite is linked once; SQLCipher opens 0.20.4's plain Room files as before. `deny.toml` allows `sqlcipher-src` (SQLite's blessing and LibTomCrypt's WTFPL).
- The whole store is encrypted while Lock the data on this phone is on. Talk already gives every store the data key as it opens (`kept::open_store`), and asks for the key before the first read when the lock is on or anything is sealed (`ensure_data_key`); a store it can't count counts as locked.
- Every `notify::Notice` and `alarm::Ring` already ends with `..Default::default()`; this file is 40 lines at most (app-lint), the rest in HISTORY.md.

## 0.25.6, step 2 (round one of the features)
- **My card (T24, on):** the first row of Contacts; with no card it opens Edit my card, then Share, Share by QR code and Edit. Kept in Talk's own store on this phone, never in Android's contacts; the family door answers `my-card` with it (`SyncApp::my_card`). Settings › Contact list › My card.
- **Statistics (T26, on):** Settings › Calls › See statistics: time on calls, texts and missed calls for the week, month or year (⋮), the weeks' strip, the top people. Counted on the phone each time; "Turn off statistics" in the ⋮.
- **Tiles and shortcuts (C6):** Dial (Talk, Phone) and New text (Talk, Messages) tiles; New text, Search contacts and the first two favourites on the icon's long press. Make it yours › Widgets, tiles and shortcuts. Android can be asked for only the first tile (Core's `requestAdd`): Talk's New text tile says how to add it.

- **Send my settings (C14):** Settings › Send my settings (four groups; Privacy and safety unticked to start) to a file, and Use settings from a file (Settings sent to you: tick what to use). Settings only, through the settings rules. Another of my phones and Someone at home (Plenty Connect's `settings-sent`) come next.
- **Sharing my card (X7) and card links (K16):** once hello has `mycard` and `my-card`, the household copy goes to `mycard` as `mycard-<person>` (name and photo on, the photo sent first by its hash; numbers, emails, addresses, work, birthday off until switched on), and the family's own cards and photos show on their contact page. With `card-links`: Share by link (My card's menu, a contact's ⋮), a 7-day read-only copy; `not-synced` says to wait for the sync.
- **The Favourites widget (T29, N2):** the first four favourites, 4 × 1; a tap calls (Talk, Phone), texts (Messages) or opens the person (Contacts). Its row in Make it yours › Widgets, tiles and shortcuts opens Core's `WidgetSettings` with the live preview: Style (Solid, Tinted, Glass, Clear), see-through, the app's or the theme's colours, Corners (Round is Android's own widget corner, `system_app_widget_background_radius`, from Android 12; square before; or Square), names, Add to home screen. The placed card is a layer at each cover (100 to 20%), as a widget can't take a see-through colour on a rounded shape; Glass's faint edge shows only in the preview.

## 0.25.6, round two (approved 31 Dec)
- **Call back later (T9, on), birthdays (X12, on), dates and gift ideas (T25, on), Tidy up (T16, on, never automatic), Bring in from other apps (T19), Block by prefix and country (T28), "Who's calling?" text (T20, off), saved phone menus (T13, off).** Each is in its own `talk_logic` module (`call_later`, `birthdays`, `gifts`, `tidy`, `bring_in`, `block_rules`, `whos_calling`, `phone_menus`).
- **Scan a business card or sign (T18):** Contacts' + (beside New contact) and Settings › Contacts. Its two text models (12 MB) download once, asked first, from plentysoftware/plenty-models `ocrs-1`, on Wi-Fi only unless switched off; pinned by size and SHA-256 (`card_scan::MODELS`), and a file that doesn't match is deleted. The photo is read on the phone and never kept; what's read opens as a new contact to check.

## Waiting on others
- Plenty Core 0.35.3: swipe rows (T5), link previews' fetcher (T3), chat bubbles (T6), flip to silence and pocket mode (T15), announcing who's calling on the ring stream (T14).
- Plenty Core 0.35.4: where a number is from, for every country (T12).
- **Next, 0.25.7** (after 0.25.6; read Plenty Connect 0.36.4's docs/api.md first): accept a ring from this phone's own person (K10, Ring one of my phones) and announce that it can; show `ok-missed` as a notice ("<name> hasn't answered their I'm OK check by <time>", Call and Text).
- Nothing else: X7 and K16 are built against Plenty Connect 0.36.3 round 7 (5f9f6ec).

## Held
- 0.25.5: picture and group messages still go from the phone's choice of SIM. Pinch (T27) is for Declan to try by hand.

## Carry list
- Still to do: 33 and 35 (Core's `app-household.yml` is one long job; Talk keeps its own Household in twelve shards).

## Decisions made for Declan
- All of them: [HISTORY.md](HISTORY.md), "Decisions made for Declan".
