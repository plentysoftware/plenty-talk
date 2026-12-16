# Plenty Talk in Rust: 0.20.4 against 0.21.0

The family rule: a rewrite keeps every feature, the same data, the same app IDs and key. This is 0.20.4 (`main`, Kotlin) feature by feature against the Rust app on `rust`. **E** = the engine has the rule (`crates/talk`, tested); **L** = the app logic has it (`crates/logic`, tested); **A** = the app does it (`crates/app`, built in GitHub's Build); **P** = seen on the Pixel (part B, not yet). Held items say why, with a suggestion, as `docs/STATUS.md`.

## Calls

- [x] Calls list, grouping, Needs you, call details, call notes (`plenty_call_extras`) · E · L · A
- [x] Dialpad, speed dial, the call screen, the call bar, conference, voicemail and Turn into words · E · L · A
- [x] Blocking, Silence unknown callers, scam checks (patterns and your own reports; no list download) · E · L · A
- [x] A SIM per number for calls (`remember_sim_<E.164>` in `Prefs`, Fossify's `PhoneAccountHandleModel`, this phone's own): read from 0.20.4, chosen on a contact's page, used when calling · L (`people.rs`) · A
- [x] A ringtone per person (Android's `custom_ringtone`, which Android's ringing plays) · L · A. 0.20.4 had no ringtone per group.

## Texts

- [x] Conversations, picture messages, reactions, one-time codes, quick replies, archive, the bin, drafts · E · L · A
- [x] Scheduled texts (`crates/logic/src/scheduled.rs`, file `talk_scheduled`): made, words or time changed, cancelled, sent now; sent on the minute by a quiet reminder (`plenty_shell::remind::QUIET`) and the app's reminder hook, also after a restart; 0.20.4's (`conversations.db`, `is_scheduled = 1`) taken over and set again · L · A
- [x] Mute for 1, 2, 6, 12 or 24 hours or until turned back on, and Unmute (`muted`, this phone's own); Notifications › Muted conversations · E · L · A
- [x] A message sound per person (`p:`) and per contact group (`g:`), the person's first (`MessageExtras.soundFor`), a channel per sound · E · L · A

## Contacts

- [x] Every account in one list, private contacts (in the lists under Show private contacts, edited and deleted in Plenty Core's store; synced as yours as 0.20.4 did, under its ids `<prefix>.<id>` with their groups' share, never written into Android's lists; a private contact from another phone stays private; new ones from 1000000, 0.20.4's first id), groups and their sharing, Edit contact, colours, the timeline, vCard in and out · E · L · A
- [x] Emergency contacts: the "Emergency contacts" group (any case), made in the contact's own account, red ✱, on a contact's page and in Settings › Contacts, then Android's emergency information offered · L · A
- [x] Find duplicates (same name, number or email) and merge: keep one, the others' details copied in, the others to the bin · E · L · A
- [x] Birthdays in Plenty Calendar: as 0.20.4, Calendar reads them from the contacts; the row opens Calendar, or says where to get it · L · A
- [x] Share a contact by QR code (0.20.4's small vCard 3.0, no photo: `vcard::compact`) · E · A
- [x] Family contacts group: the household's shared contacts kept as private contacts in "Family", groups shared with you as "Footy · Emily", two ways (a change you may make goes up on its base rev, last change wins; one shared view only is put back; adding to a group you may edit adds it for everyone; a delete goes both ways), by Plenty Core's `plenty_sync::shared_contacts` (the Kotlin `FamilyContacts`) over the private contacts (`crates/logic/src/shared.rs`). 0.20.4's map (`plenty_family_contacts`) and pull mark (`shared-contacts-v07`) are taken over, so the same private contacts stay in step; the app's own engine leaves these records alone · E (Core) · L · A

## Everywhere

- [x] Plenty Connect, phone-to-phone, folder sync, backups, Your data, the bin. Records are named as 0.20.4's `ConnectPush` named them (this install's prefix and the local id, `dev_abcdefgh.123`; the prefix comes across with the join), so what 0.20.4 sent is the same records now, not copies, and two phones' contact 123 never meet; each contact carries its groups' share (`shareFor`). A contact, call or text deleted on another device goes from this phone too (the store's bin is read as well) · L · A
- [x] App lock (0.20.4's keys in `Prefs`, this phone's own; PIN, pattern or fingerprint; Lock after) and Hide from screenshots (on unless turned off) · L · A
- [x] Notifications page (sounds, muted conversations, the ringtone's note, Android's settings) and Privacy and security page · L · A
- [x] About, Make it yours, Accessibility, Language and region, Format (Plenty Core's pages, kept in 0.20.4's `Prefs` keys, the look applied at start), Permissions (contacts, phone, call history, texts, notifications, each app its own) and the Plenty Software and About links · L · A
