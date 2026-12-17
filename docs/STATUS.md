# Plenty Talk, Phone, Messages and Contacts: status

0.21.0 (beta), the Rust rewrite on Plenty Core, branch `rust` (part A, laptop). `main` is still 0.20.4 (Kotlin). Core pieces on Core's `talk-core` (Core 0.29.0 `main` merged 17 Dec; `remind::QUIET`, `notify::make_channel_with_sound`, `open_system("emergency_info")`, `plenty_sync::shared_contacts` added; version not bumped).

## Where it's at (17 December 2026)
- **On Plenty Core 0.31.1 (17 Dec):** the `plenty-core` submodule is at the released `v0.31.1` (488bed2; a text box opens the keyboard only on a tap), not this app's own Core branch; 0.30.0's changes are in (Help's Plenty Software row answered with `Tapped::Open`, privacy and export at their defaults, Slint's private keyboard patch after the download); the Screens check uses the submodule's own `tools/screens.py` (it carries on after a form's Save) instead of the `screens-tool` branch's. Gradle gets 4 GB on GitHub on the command line (with `-p android` it never read the repo's `gradle.properties`, so packaging ran on the 512 MB default and sometimes ran out). Talk's bin in backups stays its own `bin.json` (an array, in Talk's own zip beside contacts.vcf, calls.json and texts.json; not Plenty Core's Export everything). Household builds one task at a time, as Build and Screens do. `rust` 27a72d4: Build 50003527388 and Screens 50003527241 green. Household 50003526612 (started by hand: it runs by itself only on `main`; its first run on `rust`) **red**: "the join link didn't show a Join button", and its pictures are black (it has no seed step to allow screenshots, as Screens has); for Talk's next pass.
- Part A: every screen in the handover, Edit contact and colour, the bin, Voicemail, §5.16's screens, missed calls, picture messages, `.family`, Plenty Connect, folder sync, pairing, Backups, Your data, Turn into words. Sync keeps a mirror of Android's stores in Core's store (`crates/logic/src/sync.rs`).
- 17 Dec, 0.20.4 parity (`rust` a5e8d92, Build 49865854278 green; Core `talk-core` b977ba0, Check 49861795015 green; `docs/REWRITE.md` has the whole list):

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
| Family contacts group (household's shared contacts) | Built: Core's `shared_contacts` (the Kotlin `FamilyContacts`) into private contacts in "Family" and "Footy · Emily", two ways; 0.20.4's map and pull mark taken over |
| Private contacts | Built: in the lists (Show private contacts), edited and deleted in Core's store, and synced as yours under 0.20.4's ids (`<prefix>.<id>`) with their groups' share; last change wins, deletes both ways, never written into Android's lists |
| Record ids and shares on Plenty Connect | Fixed: 0.20.4's `<prefix>.<local id>` (Rust sent bare ids: 0.20.4's records would have come back as copies, and two phones' contact 123 collided); contacts carry their groups' share |
| Settings: About, Make it yours, Accessibility, Language and region, Format, Permissions | Built: Core's shared pages (0.20.4's `Prefs` keys, the look applied at start); Permissions per app; the Plenty Software row opens plentysoftware.org |

## Held, with a suggestion
- A Kotlin member on the same phone keeping the Family group too would pull a second copy until it updates.
- Scheduled picture messages from 0.20.4 go as their words; a scheduled group text goes to each person as a text.

## Decisions made for Declan

- 16 and 17 Dec (git history of this file has details): the call bar, scam checks, missed calls, `.family`, numbers, voicemail words, a number's type, the bin as a vCard, picture messages, group ids, FUTO's English-74 after a yes, a backup folder starts daily backups.
- 17 Dec, Declan ("all yes"): **the scam check is the person's own reports plus number patterns only; no downloaded or weekly fetched list.** The list code (the FTC reader, the pinned check, `talk_scam_list_at`) is gone, and `talk_scam_check_info` no longer says "yet".
- 17 Dec, Declan: Screens pictures keep showing the app already set up for first open (no change). Every app's backup carries the bin (Talk's does: the bin's records go in with the rest).
- 17 Dec: scheduled texts from a conversation's details; a person's extras are lines on their page. Shared contacts are kept where 0.20.4 kept them (private contacts, Core's store, same ids), not as Android contacts (any app could read those); so private contacts now show in the lists. The main engine leaves others' contact records to `shared_contacts`.

## Part B checks (the Pixel, later)

- Every screen in all four apps; Edit contact; the bin and Undo; the call bar; a missed call; picture messages; voicemail; Plenty Connect, pairing and backups on two phones. New: the Family group with a household contact (view only: change it, it comes back; editable: change it on both phones); Make it yours' colours; Permissions' rows.
- Also: schedule a text two minutes ahead (and one with the phone off); emergency contact on and off; Find duplicates; ringtone and message sound; QR code read by another phone; App lock (PIN, pattern, fingerprint); each number's SIM on a dual-SIM phone.
- Declan sets Talk as default himself (answer 15).

## Screens pictures (17 Dec 2026)

- Screens screenshots were black family-wide (an app hides itself from screenshots until "Allow screenshots?" is answered). On `rust`: `tools/screens_seed.sh` writes `shared_prefs/Prefs.xml` with Hide from screenshots off before each app's first start (debug build on the emulator only, run-as; the takeover keeps it); a broken seed fails the check. Screens now runs on `rust`, packages with one Gradle worker as Build does (it ran out of memory), and on failure logs what was in front and any crash (5337dd5). The seed works ("screenshots allowed" in Screens 49888159063), but **no pictures yet: all four apps crash at start** with `dlopen failed: library "libc++_shared.so" not found`. `libplenty_talk.so` needs `libc++_shared.so` since whisper.cpp came in (a3e2e2b, 17 Dec 01:00), and no APK carries it (checked Build 49888159033's debug APKs: arm64-v8a, armeabi-v7a and x86_64 each list only `libplenty_talk.so`). So the phone APKs crash too. To fix: package `libc++_shared.so` (for example `cargo ndk --link-libcxx-shared`, or copy it from the NDK into `crates/app/jniLibs/<abi>/`) in Build, Release, Screens and Household. Then rerun Screens and check the pictures.
- **Fixed (17 Dec, `rust` 6805710):** whisper-rs-sys 0.15 links `c++_shared` on Android (its build script says so; it can't be switched to the static library from outside), so `libplenty_talk.so` lists `libc++_shared.so` as NEEDED. Build, Release, Screens and Household now run `cargo ndk ... --link-libcxx-shared`, which copies the NDK's `libc++_shared.so` beside the app's library in `crates/app/jniLibs/<abi>/`, and Build checks every APK carries it. Build 49905249942 green: all 12 debug APKs (four apps × arm64-v8a, armeabi-v7a, x86_64) carry `lib/<abi>/libc++_shared.so` beside `libplenty_talk.so`; `readelf -d` shows `libplenty_talk.so` needs only `libc++_shared.so` (now packaged) and Android's own libraries, and `libc++_shared.so` needs only libc, libm and libdl. Screens 49905250147 green (one job reran after the emulator image download failed): all four apps start in every variant and the pictures show them (Talk 33, Phone 32, Messages 29, Contacts 55). It adds about 9 MB to each debug APK (unstripped). Voice Recorder's workflows and flags are the same, but its library ends up with libc++ inside it (no `libc++_shared.so` NEEDED), so it doesn't need the extra file; no other app turns whisper on.
