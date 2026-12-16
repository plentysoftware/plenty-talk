# Plenty Talk, Phone, Messages and Contacts: status

0.21.0 (beta), the Rust rewrite on Plenty Core, branch `rust` (part A, laptop). `main` is still 0.20.4 (Kotlin). Core pieces on Core's `talk-core` (Core 0.28.0 and newest `main` merged; `PlentyMissed` and the `GroupChips` fix added; version not bumped).

## Where it's at (17 December 2026, part A done)

- Part A's earlier sessions: every screen in the handover, Edit contact and colour, the bin, Voicemail, the §5.16 screens, missed-call notifications, picture messages, `.family`, Plenty Connect, folder sync, Backups and Your data.
- 17 Dec: Pair with another device (this device's code in Core's `QrCode`, or scan the other's; the six digits checked on both; syncing every 15 minutes after); the Backups page's how often (off, daily, weekly) and keep choices, the backup password (backups locked, a locked backup asks for it when brought in) and a background job that makes them when due; voicemail's Turn into words on the phone (`crates/logic/src/speech.rs`, Core's `plenty-transcribe`, whisper.cpp built in every workflow); a contact's colour from another device set here; settings files written by the phone's side (backups, sync) no longer undone by the screens' copy (`Kept::save`).
- Sync keeps a mirror of Android's contacts, calls and texts in Plenty Core's store (`crates/logic/src/sync.rs`); calls and texts only while Talk holds both roles.
- Left: nothing for part A on the laptop; the Part B checks below.

## Scam list fetch: off

Checked 16 Dec: the FTC Do Not Call data is at `https://www.ftc.gov/sites/default/files/DNC_Complaint_Numbers_YYYY-MM-DD.csv`, one file each weekday (about 1 to 2 MB), only the last five weeks online, unverified reports (numbers can be spoofed), US numbers, public domain with attribution asked. A list pinned by SHA-256 per release can't follow files that change daily, so **the fetch stays off**. The checks run with patterns, the person's own reports (synced as `scam-reports`) and Not a scam. Suggested: a weekly GitHub job builds one small list (numbers reported at least 3 times in 5 weeks), signs it and publishes it on apps.plentysoftware.org with its SHA-256; the app fetches that weekly on Wi-Fi.

## Decisions made for Declan

- 16 Dec, earlier: the call bar, scam checks, one library, missed-call notifications, `.family`, one call window, rows passthrough, one-at-a-time packaging, numbers, voicemail words (details in git history of this file).
- 16 Dec: tapping a line in Calls opens its call details (each call, tap one for its note); the call button beside it calls back.
- 16 Dec: a number's type is tapped to move to the next (Mobile, Home, Work…), no menu; a SIM per number and ringtones per person wait for the next build.
- 16 Dec: a deleted contact goes to the bin as a vCard; bringing it back adds it to this phone (not back into a Google or DAVx⁵ account).
- 16 Dec: picture messages are kept by the app itself in Android's store (as every default texting app must); the newest 40 in a conversation show their pictures.
- 16 Dec: group ids for Kotlin members are made from the group's name (stable on every phone).

- 17 Dec: Turn into words uses FUTO's English-74 (82 MB, Voice Recorder's recommended model), downloaded once from FUTO after a yes, pinned by size and SHA-256; it's offered as a fourth button under a message with no words.
- 17 Dec: choosing a backup folder starts daily backups (answer 20); weekly keeps 4 unless the person chose.

**Question for Declan:** the scam list: the weekly signed list on apps.plentysoftware.org (above), or leave it to own reports and patterns?

## Part B checks (the Pixel, later)

- Every screen in all four apps; Edit contact on a Google and a phone contact; colour and photo; the bin and Undo.
- On a call on speaker: open a conversation, a contact, back to the call from the call bar.
- A missed call shows the notification; Call back and Text work.
- A picture message to and from the second number; voicemail on a carrier with visual voicemail.
- Join a test Plenty Connect; a contact, a call note and a text arrive on a second phone; a Kotlin 0.20.4 Contacts still shows private contacts.
- Pair two phones (both show and scan); the Backups choices, a locked backup and bringing it back in; Turn into words on a carrier voicemail.
- Declan sets Talk as default himself (answer 15).
