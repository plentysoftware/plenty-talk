# Plenty Talk, Phone, Messages and Contacts: status

0.21.0 (beta), the Rust rewrite on Plenty Core, branch `rust` (part A, laptop). `main` is still 0.20.4 (Kotlin). Core pieces on Core's `talk-core` (Core 0.28.0 and newest `main` merged; `PlentyMissed` and the `GroupChips` fix added; version not bumped).

## Where it's at (16 December 2026, part A done but pairing)

- Part A's second session: Edit contact and New contact (photo through Android's photo picker, colour swatches, the colour dialog with Pick from their photo and Back to automatic, every field group, Save your changes?), the recycle bin (contacts as vCards with photo and colour; Undo; Empty bin; export), Voicemail (Android's visual voicemail; play with Android's player, Call back, Delete), the §5.16 screens on one list screen (call details with notes, Manage the group call, archived, conversation details with mute and block, new conversation, group contacts on a held chip, blocked numbers with import and export, the full timeline, the vCard viewer, speed dial, quick replies), missed-call notifications (Call back, Text), picture messages (shown, sent, fetched, kept; our own MMS bytes in `crates/talk/src/mms.rs`), Kotlin 0.20.4 family members answered at `.family`, Plenty Connect (join by scanning the server's code, sync now, every 15 minutes, leave), sync through a folder, Backups (one a day into a picked folder, 7 kept, Back up now) and Your data (export the .zip, bring one in).
- Sync keeps a mirror of Android's contacts, calls and texts in Plenty Core's store (`crates/logic/src/sync.rs`): Android into the mirror, the round, what came back into Android; calls and texts only while Talk holds both roles.

## Left for part A's next session

- Pairing with another device: the runner, pages and Unpair are wired; showing this device's code and comparing codes needs a screen (Core's `QrCode` in a dialog). Folder sync works without it.
- Backups page: the how-often and keep choices aren't tappable yet (daily, keep 7, as family answer 20); backups aren't locked with a password yet.
- Voicemail "Turn into words" (0.20.4 used the phone's own speech engine); words kept by 0.20.4 show.
- A contact's colour arriving from another device isn't set on the new contact yet.

## Scam list fetch: off

Checked 16 Dec: the FTC Do Not Call data is at `https://www.ftc.gov/sites/default/files/DNC_Complaint_Numbers_YYYY-MM-DD.csv`, one file each weekday (about 1 to 2 MB), only the last five weeks online, unverified reports (numbers can be spoofed), US numbers, public domain with attribution asked. A list pinned by SHA-256 per release can't follow files that change daily, so **the fetch stays off**. The checks run with patterns, the person's own reports (synced as `scam-reports`) and Not a scam. Suggested: a weekly GitHub job builds one small list (numbers reported at least 3 times in 5 weeks), signs it and publishes it on apps.plentysoftware.org with its SHA-256; the app fetches that weekly on Wi-Fi.

## Decisions made for Declan

- 16 Dec, earlier: the call bar, scam checks, one library, missed-call notifications, `.family`, one call window, rows passthrough, one-at-a-time packaging, numbers, voicemail words (details in git history of this file).
- 16 Dec: tapping a line in Calls opens its call details (each call, tap one for its note); the call button beside it calls back.
- 16 Dec: a number's type is tapped to move to the next (Mobile, Home, Work…), no menu; a SIM per number and ringtones per person wait for the next build.
- 16 Dec: a deleted contact goes to the bin as a vCard; bringing it back adds it to this phone (not back into a Google or DAVx⁵ account).
- 16 Dec: picture messages are kept by the app itself in Android's store (as every default texting app must); the newest 40 in a conversation show their pictures.
- 16 Dec: group ids for Kotlin members are made from the group's name (stable on every phone).

**Question for Declan:** the scam list: the weekly signed list on apps.plentysoftware.org (above), or leave it to own reports and patterns?

## Part B checks (the Pixel, later)

- Every screen in all four apps; Edit contact on a Google and a phone contact; colour and photo; the bin and Undo.
- On a call on speaker: open a conversation, a contact, back to the call from the call bar.
- A missed call shows the notification; Call back and Text work.
- A picture message to and from the second number; voicemail on a carrier with visual voicemail.
- Join a test Plenty Connect; a contact, a call note and a text arrive on a second phone; a Kotlin 0.20.4 Contacts still shows private contacts.
- Declan sets Talk as default himself (answer 15).
