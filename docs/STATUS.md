# Plenty Talk, Phone, Messages and Contacts: status

0.21.0 (beta), the Rust rewrite on Plenty Core, branch `rust` (part A, laptop). `main` is still 0.20.4 (Kotlin). Core pieces on Core's `talk-core` (Core 0.29.0 `main` merged 17 Dec; `remind::QUIET`, `notify::make_channel_with_sound`, `open_system("emergency_info")` added; version not bumped).

## Where it's at (17 December 2026)

- Part A: every screen in the handover, Edit contact and colour, the bin, Voicemail, §5.16's screens, missed calls, picture messages, `.family`, Plenty Connect, folder sync, pairing, Backups, Your data, Turn into words. Sync keeps a mirror of Android's stores in Core's store (`crates/logic/src/sync.rs`).
- 17 Dec, 0.20.4 parity (`rust` aede2b9, Build 49856245437 green; `docs/REWRITE.md` has the whole list):

| 0.20.4 | Rust 0.21.0 |
|---|---|
| Scheduled texts | Built: make, change words or time, cancel, send now (conversation details › Scheduled texts); quiet reminders sent on the minute; 0.20.4's taken over and set again |
| Emergency contacts | Built: the "Emergency contacts" group (made in the contact's account), red ✱, a contact's page, Settings › Contacts › Emergency contacts, the phone's emergency information |
| Find duplicates, merge | Built: Settings › Contacts › Find duplicates; keep one, the rest copied in and to the bin |
| Birthdays in Plenty Calendar | Built as 0.20.4: Calendar reads them itself; opens Calendar or says where to get it |
| Ringtone per person; sound per person and group | Built: Ringtone and Message sound on a contact's page, a group's sound on its page, Notifications › Sounds; texts use a channel per sound. 0.20.4 had no ringtone per group |
| Mute a conversation | Built: 1, 2, 6, 12, 24 hours or until turned back on, Unmute, Notifications › Muted conversations |
| Share a contact by QR code | Built: a contact's page › Share by QR code (0.20.4's small vCard) |
| App lock, Hide from screenshots | Built: Privacy and security, Core's lock screen (never over a call), Lock after; hide on unless turned off |
| SIM per number | Built for calls (0.20.4's `remember_sim_*`, read and written); with two SIMs a contact's page shows each number's SIM, a tap moves to the next |
| Scam check's words | Fixed: patterns and your own reports, no list download |
| Family contacts group (household's shared contacts) | **Held**: needs a Core piece (below) |

## Held, with a suggestion

- **Family contacts group.** 0.20.4's `FamilyContacts` pulls the household's contacts (`shared-contacts-v07`) into a private "Family" group, two ways. Core's `plenty-sync` has no shared-contacts pull. Suggested: a Core `plenty_sync::shared_contacts` (pull, base revisions, view-only put back) on `talk-core`, then Talk keeps them as private contacts in "Family" (about a day). Kotlin 0.20.4 members keep theirs meanwhile.
- **Settings pages that don't open yet:** About, Make it yours, Accessibility, Language, Format, Permissions (Notifications and Privacy now do). Suggested: build them from `plenty_ui::settings` as Bookmarks' `Nav` does (half a day).
- **Scam list fetch:** off (16 Dec): the FTC files change daily and can't be pinned. Suggested: a weekly signed list on apps.plentysoftware.org. **Question for Declan:** that, or own reports and patterns only?
- Scheduled picture messages from 0.20.4 go as their words (their pictures weren't kept); a scheduled group text goes to each person as a text.

## Decisions made for Declan

- 16 and 17 Dec (git history of this file has details): the call bar, scam checks, missed calls, `.family`, numbers, voicemail words, a number's type, the bin as a vCard, picture messages, group ids, FUTO's English-74 after a yes, a backup folder starts daily backups.
- 17 Dec: scheduled texts are made from a conversation's details (no new screen); a person's extras (SIM, ringtone, sound, emergency, QR) are lines on their page, each a tap.

## Part B checks (the Pixel, later)

- Every screen in all four apps; Edit contact; the bin and Undo; the call bar; a missed call; picture messages; voicemail; Plenty Connect, pairing and backups on two phones.
- New: schedule a text two minutes ahead (and one with the phone off); emergency contact on and off; Find duplicates; ringtone and message sound; QR code read by another phone; App lock (PIN, pattern, fingerprint); each number's SIM on a dual-SIM phone.
- Declan sets Talk as default himself (answer 15).
