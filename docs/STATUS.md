# Plenty Talk, Phone, Messages and Contacts: status

**0.22.0 (beta), branch `rust`, not released** (the main session releases). Released: 0.21.0 (17 Dec, Rust, tag `v0.21.0`); before it 0.20.4 (Kotlin, tag `v0.20.4`). Version codes 0.22.0: Talk 26, Phone, Messages and Contacts 24 (×10 + 1, 2, 3 per processor).

## 0.22.0 (18 Dec, the alignment round)
- **Plenty Core 0.32.0** plus plenty-core#16 (`talk-roles`, d416096: the phone and texting roles read from Android's `RoleManager`; `Telephony.Sms.getDefaultSmsPackage` said nobody, so the Messages banner and the role question never went away). The submodule points at d416096 until #16 is merged. Slint from `tools/slint.sh`; GPL-3.0-only; `sync_restoring` with Talk's own restore (`sync::Restore`: only an old install on this same phone, whose local ids are still Android's rows here; another phone's come down as another device's); Other ways to sync's `open_phone`/`open_folder` and Transfer's six buttons answered (`more::transfer_action`, `backups::everything`/`bring_in_bytes`).
- **The Pixel's broken items (findings 1.2.0 §14 and §28):** the stuck banner and the role question (Core #16); a new contact goes to the account most contacts are in, or the one chosen in Settings › Accounts, the others tried when one turns it away (Android 16 refused "this phone"), and the permission is blamed only when it isn't given; Back: the window takes the focus back on every screen change (`changed screen`); Paste a join link is back; Back from Join or Bring in a backup on first open goes back to first open (Bring in a backup went to the tabs); Sync with another device opens its page; a number kept twice shows once.
- **UI items:** one main action while a tab is empty (no +, no search, no chips); New contact asks the name before the colour; the dialpad's 1 reads "1. Hold for voicemail"; Settings' search finds rows on every page; Settings › Voicemail has Voicemail messages and Call voicemail (the walk stopped at a page with a row of its own name); Blocking is "Blocking and scams".
- **Alignment findings part 3 §1:** the Pin row's + picks someone to pin; Transfer between devices works; empty screens; speed dial's keys pick a contact, Set and Add say what to type when the box is empty, a quick reply opens to change it; What this app sends (contacts, call history, texts) honoured by Plenty Connect, the paired device and the folder (`sync::SENDS_FILE`); Screens pictures in True black (seed); Screens up to 180 minutes; Household walks again after a reinstall and joining again.
- Runs: see the end.

## Feature parity (0.22.0)
Against 0.20.4 (README, `docs`, its activities and Fossify's settings keys) and everything agreed since. ✓ built and tested in the logic or engine; ◐ built, waits for the Pixel.
- ✓ Calls list, grouping, Needs you, call notes · ✓ filter All/Missed/Incoming/Outgoing and search (0.22.0) · ✓ select calls to delete, Clear call history (0.22.0) · ✓ deleted calls and texts to the recycle bin (0.22.0)
- ✓ Call details: each call and its note, Call, Text, Add a contact or Add to someone, Copy, Block/Unblock, This is a scam/Not a scam, Delete (0.22.0)
- ◐ Dialpad, speed dial (keys pick a contact, 0.22.0), the call screen, the call bar, hold, merge, swap, conference · ◐ missed-call notification with Call back and Text
- ✓ Blocking: blocked numbers (list, add, import, export), from call details and a conversation · ✓ blocked words (0.22.0) · ✓ block unknown and hidden numbers · ✓ Silence unknown callers
- ✓ Scam checks (patterns and your own reports, no list) · ✓ Suspicious number and Potential scam on calls and conversations (0.22.0) · ✓ send scam numbers to voicemail
- ◐ SIM per number (with two SIMs a contact's page picks it; otherwise Android asks)
- ✓ Voicemail list, play, delete, Turn into words on the phone · ✓ Call voicemail
- ✓ Conversations, picture messages, reactions, one-time codes, quick replies (add, change, remove), archive, drafts, delivery reports, long and group texts as MMS, carrier's size
- ✓ Message actions: Copy, Forward, Delete (0.22.0) · ✓ delete a conversation (0.22.0) · ✓ pin conversations to the top (0.22.0, 0.20.4's `pinned_conversations`) · ✓ search conversations (0.22.0)
- ✓ Scheduled texts (the clock beside Send, 0.22.0; a conversation's details › Scheduled texts) · ✓ mute 1 to 24 hours or until unmuted · ✓ a message sound per person and per group
- ✓ Contacts: every account in one list, private contacts, groups and their chips, Favourites chip (0.22.0), a contact's groups switched on Edit contact (0.22.0), Edit contact, colours, timeline, vCard in and out, Share by QR code
- ✓ Accounts: which accounts show, where new contacts go (0.22.0) · ✓ Tapping a contact: open, call or edit (0.22.0, `on_contact_click`) · ✓ Open on a tab (0.22.0, `talk_start_tab`)
- ✓ Emergency contacts · ✓ Find duplicates and merge · ✓ Birthdays in Plenty Calendar · ✓ ringtone per person · ✓ the Family group (household's shared contacts)
- ✓ Pin someone from the Pin row's + (0.22.0) · ✓ pinned people (up to 8)
- ✓ Plenty Connect (paste a join link and scan; join screen from a link), What this app sends (0.22.0), restore after a reinstall (0.22.0) · ◐ Sync with another device, sync through a folder · ✓ Backups, Your data, Transfer between devices (0.22.0) · ✓ recycle bin
- ✓ App lock, Hide from screenshots · ✓ Make it yours, Accessibility, Language and region, Format, Notifications, Permissions, About, Help, Send feedback, Settings search (0.22.0)
- Left out, with the reason: 0.20.4's `auto_backup` and `auto_backup_contact_sources` (Fossify's contacts backup) are replaced by Settings › Backups, which backs up contacts, calls and texts; `mms_file_size_limit` is replaced by "as big as the carrier allows" (0.21.0 decision). A new contact group is made in its account (Google Contacts, DAVx⁵: a group belongs to an account); Talk puts people in and out of the groups there are. Join Plenty Connect's "use the Plenty Connect on this phone" waits for Plenty Core 0.33.0 (the brief's step 5).

## Left, and why
- **Old GitHub releases** (v0.20.1 back to v0.1.0, 23; Standard §16.5 keeps two): deleting them was refused by this session's permission check (a destructive action). Needs the main session or Declan: `for t in v0.20.1 v0.20.0 v0.9.0 v0.8.4 v0.8.3 v0.8.2 v0.8.1 v0.8.0 v0.7.4 v0.7.3 v0.7.2 v0.7.1 v0.7.0 v0.6.3 v0.6.2 v0.6.1 v0.6.0 v0.5.0 v0.4.0 v0.3.0 v0.2.0 v0.1.1 v0.1.0; do gh release delete "$t" --repo plentysoftware/plenty-talk --yes; done` (tags stay).
- **Contacts › Make it yours › Accent did nothing on the Screens walk:** the row is Plenty Core's colour row, the same in all four apps and handled the same way; nothing in the code differs for Contacts. Check on the Pixel.
- **Update test** (findings part 3 §0.3): `.github/workflows/update-test.yml` with `tools/update_test.sh`, run by hand after the release: each app installed over 0.20.4 (the Kotlin release) and 0.21.0, and 0.20.4 straight to the newest, started and still running without a crash each time. Filling 0.20.4 with made-up data first needs a driver for its Kotlin screens; the takeover itself is tested byte for byte in `crates/logic/src/takeover.rs`.
- **Tablets' one stretched column** (part 3 §0.8): waits for Plenty Core's two-column list piece.
- Scam reports sync once Plenty Connect has `scam-reports` (plenty-connect#12).

## Held, with a suggestion
- A Kotlin member on the same phone keeping the Family group too would pull a second copy until it updates.
- Scheduled picture messages from 0.20.4 go as their words; a scheduled group text goes to each person as a text.

## Decisions made for Declan
- 18 Dec: new contacts go to the account most contacts are in until one's chosen (Settings › Accounts › New contacts go to), with the others tried in turn. Deleted calls and texts go to the recycle bin when it's on, as 0.20.4. What this app sends' switches stop a kind syncing both ways (not only sending). After a reinstall only an old install on the same phone is taken back as this phone's.
- 17 Dec and before: see this file's history (scam check without a list, Family group as private contacts, backups carry the bin, Screens pictures set up past first open).

## Part B checks (the Pixel, later)
Every screen in all four apps with Talk as the phone and texting app; the banner gone; New contact saved; Back on every page; Paste a join link; pairing and folder sync; Transfer's buttons; call details' actions; Select calls and Clear call history; blocked words; Copy, Forward and Delete on a text; Delete conversation; pinned conversations; scheduled text from the clock; Accounts; pin from +; speed dial pick; Contacts' Accent; a SIM per number on a dual-SIM phone; App lock.

## Runs

Paused 18 Dec, 18:50 (laptop drive at 63°C), watching the 0.22.0 runs. Build 50248893538 green (84ec940); Screens 50248893543 (84ec940) queued; Household 50254118439 (1307d89) running. Next: watch them to the end, fix anything red, then fill this section with the final ids.
