20261216 · Plenty Talk Rust outline · 1.0.0

# Plenty Talk, Phone, Messages and Contacts in Rust: the outline

**For:** Declan, and the next session on Talk. **From:** the Talk helper, 16 December 2026 (part A, laptop only). **Built from:** `Handovers/20261214 Plenty Talk design handover 1.0.0.md`, the 31 mock-ups in `Designs/`, the family review answers (14 Dec), the new apps and privacy answers (16 Dec, item 12 and 15), the rebuild playbook 1.0.0, and today's Kotlin (`main` 21a8160, 0.20.4, shared code c0a848f). Declan's go for the whole rebuild (answer 1: "Talk in, last") stands, so this outline is built straight away, as the other fifteen apps were.

## 1. One codebase, four apps

| | Talk | Phone | Messages | Contacts |
|---|---|---|---|---|
| App ID | `org.plentysoftware.talk` | `.phone` | `.messages` | `.contacts` |
| Tabs | Calls · Messages · Contacts | Calls · Contacts | Messages · Contacts | none (group chips) |
| Roles asked | phone and texting | phone | texting | none |
| Colours (app · accent) | #13233F · #17A35B | #0E4A4A · #FFD166 | #1E4FB3 · #FFB703 | #C0265E · #FFC23D |

- **One Rust library** (`crates/app`, `libplenty_talk.so`) for all four. It knows which app it is from its package name (`org.plentysoftware.<flavour>[.debug]`), so a single `cargo ndk` build serves the four APKs. The parts an app doesn't have are never shown and never asked for.
- **`android/`** has four Gradle product flavours (`talk`, `phone`, `messages`, `contacts`), each with its own app ID, name, icon, manifest additions (only Phone and Talk declare the in-call and call-screening services; only Messages and Talk the SMS and MMS receivers), and version from `gradle.properties` (`VERSION_*`, `PHONE_*`, `MESSAGES_*`, `CONTACTS_*`). Three processors each: twelve release APKs.
- **Versions:** 0.21.0 for all four. Codes: Talk 25, Phone 23, Messages 23, Contacts 23 (each one above 0.20.4's), each APK × 10 + 1, 2 or 3 per processor (arm64 highest), as Calendar.
- **Same key** (alias `plenty-maps`) and the same app IDs, so each updates in place.

## 2. The crates

| Crate | What | Tested |
|---|---|---|
| `crates/talk` (the engine) | Plain Rust, no phone: settings keys and defaults (§6), records for Plenty Connect exactly as `TalkSync`/`TalkRestore` (contacts, groups, calls with notes, messages), call notes (`plenty_call_extras` entries, `CallExtras.plan`), message extras (`muted`, `sounds`, `quick_replies`, code deletes), contact groups (`shares`, `local`, group ids), the takeover readers (§5), `calls.json` and `texts.json` both ways, vCard 2.1/3.0/4.0 in and 4.0 out with `X-PLENTY-COLOUR`, phone numbers (digits, matching, Australian formatting), call grouping and Needs you, one-time codes, reactions, contact colours (automatic from the name, contrast, bubble tint, a photo's main colour), duplicates, scam checks (§9), the backup .zip | On the laptop (`cargo test -j 4`) and in Build |
| `crates/logic` (`talk-logic`) | The app without screens: Plenty Core's store, the takeover run (reads the old files and databases with `rusqlite`), the bin, Plenty Connect rounds, phone and folder sync, Your data, the Settings pages, through a `Phone` trait so it's tested on a computer | In Build |
| `crates/app` | The screens (Slint on `plenty-ui`), the shell hooks, the call bar | In Build (computer and Android) |

Crates (all checked by `cargo deny`): `serde_json`, `sha2`, `base64`, `jiff`, `rusqlite` (bundled SQLite, takeover only), `zip` (already in Plenty Core's backup), Plenty Core's own. **Phone numbers:** our own small Australian-first rules instead of `phonenumber` for 0.21.0 (decision in STATUS: the `phonenumber` crate's metadata is large and its matching isn't needed for "last nine digits", which is today's rule everywhere). **vCard and MMS:** our own code (facts only: the vCard field names and the MMS standard). **Voicemail words:** left as today's (the phone's own speech engine, if it has one; nothing sent); no Whisper in 0.21.0, so no record-audio permission.

## 3. Plenty Core (branch `talk-core`, worktree `~/plenty/plenty-core-talk`)

### 3.1 The shell (Java, the smallest class for each job; each hands straight to Rust)

New modules, none of them a name already taken (checked against `origin/main`):

| Module | Java | What |
|---|---|---|
| `roles` | `PlentyRoles` | Ask Android for the phone (`ROLE_DIALER`) and texting (`ROLE_SMS`) roles, one after the other; whether each is held; open Android's Default apps page |
| `telecom` | `PlentyInCall` (InCallService), `PlentyScreening` (CallScreeningService), `PlentyCallScreen` (the call activity, over the lock screen), `PlentyTelecom` | Calls ringing here, answer, decline, end, hold, mute, speaker/earpiece/Bluetooth, keypad tones, add call, merge, swap, conference; placing a call (`tel:`, `DIAL`, `CALL`); the ongoing and incoming call notifications with full-screen intent; the proximity wake lock; blocking and Silence unknown callers; the call log read and write; SIMs (phone accounts); voicemail number |
| `texting` | `PlentySmsIn` (SMS_DELIVER receiver), `PlentyMmsIn` (WAP_PUSH_DELIVER), `PlentyRespond` (respond-via-message service), `PlentyCompose` (the `sms:`/`smsto:`/`mms:`/`mmsto:`/share door), `PlentySms` | Texts arriving and sending, sent and delivered reports, the SMS and MMS stores read and written, MMS through `SmsManager.sendMultimediaMessage` with our own PDU from Rust, blocked numbers (`BlockedNumberContract`) |
| `contacts` (Calendar's, extended) | `PlentyContacts` (extended) | Calendar's birthdays stay as they are. Added: every contact with its numbers, emails, addresses, dates, groups, starred, photo and account; writing a contact (insert, update, delete, star); groups; accounts |
| `talkhome` | `PlentyTalkHome` (provider at `<package>.family`, permission `org.plentysoftware.permission.FAMILY`) | The four apps' shared private contacts and bin, answering today's methods (`contact.get`, `contact.number`, `contact.star`, `contact.ringtone`, `contact.put`, `contact.delete`, `group.put`, `group.delete`, the lists) so a Kotlin 0.20.4 family member keeps working while the four update one at a time |

Reused as they are: `notify`, `alarm` (scheduled texts), `sound` (sound per person), `screen` (over the lock screen), `shortcut` (the `launch_dialpad` shortcut), `inbound`, `scan` (QR), `nearby`, `biometric` (app lock), `job`.

**Missed-call notifications** (handover §15): Android sends `ACTION_SHOW_MISSED_CALLS_NOTIFICATION` to the default phone app and stops showing its own. Today's app doesn't post one, so Talk as default means no missed-call notification at all. Suggested answer, built: post one, with Call back and Text (it was Android's behaviour before Talk was default, so nothing new for people). In STATUS as a decision for Declan to check.

### 3.2 `plenty-ui` pieces (Slint, for every app)

1. `GroupChips`: chips in the top bar under the search, scroll sideways, chosen one filled (Contacts; Wallet later).
2. `PinnedRow`: up to 8 people or things, 2 rows of 4, an add slot, hold to move.
3. `Person`: photo or initial, ring or fill in a given colour, four sizes (list, pinned, header, call card), text dark or light by 4.5:1.
4. `ColourWheelDialog`: the Make it yours wheel as a dialog any app opens.
5. `LetterStrip`: the fast-scroll letters.
6. `CallButtons`: the 3 × 2 grid with on and off states, the round red End call and Decline (the agreed exception), the round accent Answer.
7. `CallBar`: the pinned call bar (§4.1).
8. Icons: voicemail, people (Accounts), dialpad, add call, merge, swap, speaker, mute, hold, end call, archive outline, note, scam (a shield with "!").
9. Words (`plenty_core_` keys): the pairing steps say "device" ("Pair a device", "Scan the other device's code", "Waiting for the other device…", "Send to a device nearby").

## 4. The screens

Everything in the handover's §5 and §10 inventory, in the §5 frame, built from `plenty-ui` only. Phone, Messages and Contacts are Talk's screens without the parts they don't have.

### 4.1 New: during a call, the app stays usable (Declan, 16 December 2026)

- Opening Talk, Phone, Messages or Contacts while a call is on opens the app as normal: its last screen or tab, with Calls, Messages and Contacts all usable (today's app always jumps to the call).
- **The call bar** sits pinned at the top of every screen while a call is on: the name or number, the running time, and **Mute**, **Speaker** and **End**. Tapping it opens the full call screen.
- From the call screen, **Back to Talk** (and Android's Back) returns to the app without ending or holding the call.
- An incoming call still shows the full ringing screen.
- The ongoing-call notification and the in-call screen stay as ways back to the call.
- While on a call, Talk's own shortcuts (tapping a number in a text, Call on a contact, call back in Calls, the dialpad's Call) never start a second call silently: a Plenty dialog asks **Add call**, **Swap** (put this call on hold, call them) or **Cancel**.
- Built as: the in-call service keeps the call state in Rust (`telecom::calls()`), the call screen is its own activity over the lock screen (so Back leaves the main screens untouched), and every screen of the main app draws `CallBar` when there's a call.

### 4.2 Order of screens

Calls and Dialpad, the call screens, Messages and a conversation, Contacts and a contact's page, Edit contact and colour, first open and the default-app step, Settings (every page in the handover §7), then the §5.16 screens (call details, conference, archived, conversation details, new conversation, group contacts, blocked numbers, timeline, vCard viewer, speed dial, quick replies), Voicemail and the Recycle bin.

## 5. The takeover (0.20.4's data, read once, never changed)

| Old | Where | Into |
|---|---|---|
| Settings | `shared_prefs/Prefs.xml` (Fossify Phone, Messages, Contacts configs and Talk's keys, §6) | Plenty Core's settings, same keys; `remember_sim_*` this phone's own |
| Call notes | `shared_prefs/plenty_call_extras.xml`: `note_<call id>` = `{"at", "text", "changed", "n"}`; before 0.20.0 one `call_notes` entry | One entry per call, kept with the same rules (`plan`: a waiting note stays waiting; two calls at the same moment and an old note without a number are not guessed) |
| Silence unknown callers | `plenty_silence_unknown` in `Prefs.xml` (older: `silence_unknown` in the call extras) | The same setting |
| Message extras | `plenty_message_extras.xml`: `copy_codes`, `delete_codes`, `mms_carrier_max`, `quick_replies` (a JSON list), `muted` (`{thread: until ms}`), `sounds` (`{"p:…"/"g:…": {"label", "uri"}}`), `temporarily_pending_code_deletes` | Settings; `muted` and `sounds` this phone's own |
| Contact groups' sharing | `plenty_contact_groups.xml`: `shares` (`{group: share}`), `local` (a set) | The same |
| Backups | `plenty_talk_backup.xml`: `daily`, `server`; `tree_folder`, `last_backup`, `last_problem` (this phone's own) | Plenty Core's Backups (daily on → one a day, keep 7, family answer 20) |
| Voicemail words | `plenty_voicemail.xml`: `<voicemail id>` = the words | Kept, this phone's own |
| Messages' own database | `databases/conversations.db` (Room 11): `conversations.archived`, `messages` with `is_scheduled = 1` (scheduled texts), `recycle_bin_messages`, `drafts`, pinned (`pinned_conversations` in `Prefs.xml`) | Archive, scheduled texts (set again with exact alarms), the bin (as texts in Plenty Core's bin), drafts |
| Private contacts | `databases/local_contacts.db` (Room 3): `contacts` and `groups` (Gson lists for numbers, emails, events, addresses, IMs, websites, groups; photo as a blob) in the family's home app (the first of Talk, Contacts, Phone, Messages installed) | Plenty Core's store in the home app, still shared through `<package>.family` |
| The bin | `files/plenty_recycle_bin.json` (shared `PlentyBin`: kinds for contacts, calls, texts) | Plenty Core's bin takeover, kinds kept |
| Android's contacts, call log, SMS and MMS | Android's own stores | Stay where they are |

Every reader is tested byte for byte against files in the exact shape 0.20.4 writes (vectors in `crates/talk/tests/vectors/`, made from the Kotlin serialisers' rules: kotlinx for `calls.json` and `texts.json`, Gson for the private contacts columns, Android's XML for `shared_prefs`). Part B adds real files from a 0.20.4 install filled with made-up data.

## 6. Settings: keys and defaults (from the code, unchanged)

`Prefs.xml`: `talk_show_needs_you` true · `talk_start_tab` "" · `talk_hidden_tabs` {} · `talk_last_tab` · `plenty_silence_unknown` false · `group_subsequent_calls` true · `open_dial_pad_at_launch` false · `disable_proximity_sensor` false · `disable_swipe_to_answer` false · `dialpad_vibration` true · `dialpad_beeps` true · `hide_dialpad_numbers` false · `always_show_fullscreen` false · `speed_dial` "" · `remember_sim_*` (this phone) · `show_call_confirmation` false · `on_contact_click` · `start_name_with_surname` false · `show_contact_thumbnails` true · `show_phone_numbers` false · `show_only_contacts_with_numbers` false · `ignored_contact_sources_2` {"."} · `show_contact_fields` · `merge_duplicate_contacts` true · `show_private_contacts` true · `format_phone_numbers` true · `block_unknown_numbers` false · `block_hidden_numbers` false · `auto_backup` false (with its folder and file name) · `auto_backup_contact_sources` · `show_character_counter` false · `use_simple_characters` false · `send_on_enter` false · `enable_delivery_reports` false · `send_long_message_mms` false · `send_group_message_mms` false · `mms_file_size_limit` · `lock_screen_visibility` · `keep_conversations_archived` false · `use_recycle_bin` true · `blocked_keywords` {} · `pinned_conversations` {} · `custom_notifications` {}.

New: `talk_scam_check` true · `talk_scam_block` false · `talk_scam_not_scam` (this phone's list of numbers marked "Not a scam") · `talk_scam_list_at` (this phone's) · `contact_colours` (in the store, travels with contacts).

## 7. Plenty Connect and other sync (records unchanged)

- `contacts`: `{"name": {"given","family","middle","prefix","suffix","display"}, "phones": [{"type","number"}], "emails": [{"type","address"}], "addresses": [{"type","street","city","region","postcode","country"}], "org", "birthday", "notes", "groups": [names], "starred", "source", "groupIds"?}`, id = Android's contact id; groups as `{"kind": "group", "name"}` with id `G` + the first 12 bytes of SHA-256(name) in hex. **New field:** `colour` (`"#RRGGBB"` or `null`), which old apps leave alone. Contacts in groups kept on this phone are never sent; shared with the best right of their shared groups (`ContactGroups.shareFor`).
- `calls`: `{"number", "name", "type" (incoming, outgoing, missed, rejected, blocked, voicemail), "start", "duration", "sim", "note"?}`, id = the call log id; `note` only to a server with the `call-notes` feature, `null` when taken away. Phone sync leaves out `name` and `sim`.
- `messages`: `{"thread", "addresses": [number], "type": "in"/"out", "body", "date", "read", "sim", "parts": []}`, id `sms<id>`. Phone sync leaves out `thread`, `sim`, `parts`, drafts and binned texts.
- **New:** `scam-reports` (the person's own "This is a scam" numbers, last nine digits and when), private to the person, through the same push. Needs nothing new on the server (a private collection in Talk's app entry; on the Plenty Connect chat list to confirm).
- The server's reasons are shown as today (`summary`: the first by name with why, and how many more).
- Phone sync of calls and texts waits until the app holds both roles (Android only lets that app write them).

## 8. Being the default phone and texting app

First open (one screen), then the default-app step (Talk: both roles; Phone: phone; Messages: texting; Contacts: none), its help only if Android says no. **Not now** leaves the Calls and Messages tabs with today's card and its button.

## 9. New: scam call and scam text checks (Declan, 16 December 2026, answer 12)

- **What it does:** each incoming call and text is checked on the phone against a list of known scam numbers. A match shows **Potential scam** (a number on the list) or **Suspicious number** (a pattern: hidden or spoofed-looking numbers, a text with a known scam link or wording) on the ringing screen, in Calls, in the conversation and on the notification. Numbers never leave the phone.
- **The list:** fetched as a whole list, pinned by SHA-256 per release and refreshed about weekly over Wi-Fi, under **Going online** (family answer 27) as a switch, on by default. Plus the person's own **This is a scam** numbers (synced through Plenty Connect) and **Not a scam** per number (this phone's).
- **Setting, off by default:** "Send numbers on the list to voicemail" (Phone: the call is rejected quietly through the call-screening service and still shows in Calls; Messages: the text goes to Blocked).
- **The source:** no free, openly licensed, downloadable list of scam numbers covers Australia as far as this helper could find (Scamwatch and the ACMA publish reports and advice, not number lists). Worldwide, the only large free list found is the US Federal Trade Commission's Do Not Call complaints data (a US government work, so public domain; daily CSV files of the numbers people reported; US numbers only; the exact address and file shape to be confirmed before the first fetch is switched on). Suggested answer, built: the matching engine takes any list in a simple pinned format; 0.21.0 ships with the FTC list for US numbers, the person's own reports, and the pattern checks (which work in Australia from day one); and a household list on Plenty Connect (everyone's "This is a scam" shared within the household) is suggested for Plenty Connect 0.32. Declan to confirm the FTC source (see Questions).

## 10. Order and time

| Pass | What | Where |
|---|---|---|
| 1 | This outline | Inbox |
| 2 | The engine with tests (takeover byte for byte, records, notes, vCard, JSON, numbers, codes, colours, scam checks) | `crates/talk`, laptop tests |
| 3 | Core: shell modules (§3.1), `plenty-ui` pieces (§3.2), words | `talk-core`, Core Check on GitHub |
| 4 | `crates/logic`, `crates/app`, `android/` (four flavours), `build.yml`, `release.yml`, `screens.yml` and `household.yml` building the Rust apps, `proguard-rules.pro` | `rust`, Build on GitHub |
| 5 | Core's newest `main` merged into `talk-core` | |
| Part B | The Pixel 9a: every screen in all four apps, the call bar check, the scam check, the takeover from a filled 0.20.4, the default roles (Declan sets Talk as default himself, answer 15) | Phone |

Time: part A two to three long sessions (the biggest app of the sixteen: about 25,000 lines across the four apps); part B two sessions.

## 11. Questions only where Talk works differently

1. **Missed-call notifications** (built as suggested: post one with Call back and Text).
2. **The scam list source** (built as suggested: FTC Do Not Call data for US numbers, own reports, pattern checks; a household list later).
3. **Mixed families:** while the four update one at a time, a Kotlin 0.20.4 Contacts may be the private contacts' home. Built as suggested: the Rust app keeps answering today's `<package>.family` methods, so either can be the home.

Everything else reuses the family answers: delete to the bin with Undo (36), the bin's export (38), Hide from screenshots on (23), every notification can be turned off (26), Going online switches (27), backups one a day keep 7 (20), "device" in the pairing words, 0.21.0 (73).
