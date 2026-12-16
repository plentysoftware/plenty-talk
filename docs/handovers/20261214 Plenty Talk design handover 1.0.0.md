20261214 · Plenty Talk design handover · 1.0.0

# Plenty Talk (with Phone, Messages and Contacts): design handover for the Rust rewrite

**For:** Claude Code, building Plenty Talk, Plenty Phone, Plenty Messages and Plenty Contacts again in Rust on Plenty Core. **From:** the Plenty Talk design chat, 14 December 2026. That chat read the repo (`main` at 0.20.4, `a69bd2c`, with the shared code at `3c7eaa8`, and the screenshots on `ci-results`), the Standard 2.4.0, the app layout sheet 1.0.0, the new-app starter 2.4.0, the Plenty Core guide 1.5.0, Plenty Core look changes 1.2.0, the Plenty Calculator design handover 1.0.0 and the app's card. **Replaces:** `20261212 Plenty Talk rewrite handover 1.1.0.md`; move that one to `9-Old/`.

This is turn 10 of 14 in the move to Rust: the four most-used apps, leaving Fossify, and the phone's default phone and texting roles. Nothing may get slower than today. Where this handover and `plenty-ui` disagree, fix `plenty-ui` first (Standard §17 rule 9), not the app.

## Contents

1. Read this first
2. Decisions Declan made (14 December 2026)
3. The four apps: what stays the same
4. Today's app against the Standard: every difference and its fix
5. The screens
6. Contacts: editing and each contact's colour (new)
7. Settings
8. Being the phone's default phone and texting app
9. Data: what's kept, what syncs, the takeover, import and export
10. Inventory: the definition of done
11. Crates and the shell
12. For Plenty Core and the Plenty Connect chat
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **Rules that never bend:**
  - no Claude credit anywhere (no `Co-Authored-By`, no `Claude-Session`, nothing in commits, PRs, notes, files or comments)
  - commits as `Declan Plenty <support@plentysoftware.org>`
  - hold new ideas and bugs in `docs/STATUS.md` under Held until Declan says "go"
  - plain Australian English, "people" never "users"
  - every document for Declan named `YYYYMMDD Title X.Y.Z`, with the same as its first line
  - exact copy-paste commands with real values
- **Outline first.** Before writing code, give Declan the rewrite outline (Standard §17 rule 7, Plenty Core guide §17 step 2): the inventory, the shell work, what `plenty-ui` lacks, the crates, the order, how long. Wait for his go. This handover is what the outline is built from.
- **Our own code.** Today's Kotlin (and the Fossify Phone, Messages and Contacts code under it) is a guide to what the apps do. Don't copy it, or any other project's code. Facts aren't code and can be used: Android's call-log and SMS column names, vCard field names, MMS rules.
- **Android first.** No iPhone work, designs or documents.
- **Click-testing** is Declan's, on his Pixel 9a. Run every code check yourself, fully.
- **The four apps are one repo and one Rust app crate**, built four ways (Talk, Phone, Messages, Contacts), as today. Design, build and check all four together. A change to one is checked in all four.
- **Pictures:** the mock-ups are in `4-Apps/Talk/Designs/` (list in §16), drawn in true black, the default. Where a screen has no picture, today's app is the design, as §5 describes, with the §4 fixes. Today's screenshots are on `ci-results` in `screens/<app>-<variant>/shots/`. Talk's own sets there come from an older build (About says 0.8.1); the 0.20.4 sets are `messages-*`, `contacts-*`, `phone-dim-dark` and `phone-large-text`. The design canvas is Declan's, in Claude ("Plenty Talk design").

## 2. Decisions Declan made (14 December 2026)

| Decision | Why |
|---|---|
| **Phone and Messages keep two bottom tabs** (Calls / Contacts; Messages / Contacts). Talk keeps three, and drops to two or one when tabs are turned off. Contacts has no bottom bar | An exception for the Talk family, like Price Tracker's Settings tab: the tabs are what each app does. The Standard says 3 to 5, so it goes on the Plenty Connect chat list (§12) |
| **The call screen uses a round red End call and Decline** | Everyone recognises them in a hurry. A named exception to "red only as text for Delete, Reset and Leave" (§12). Answer stays in the accent |
| **New in the rewrite release itself:** the Voicemail screen; group chips in Contacts; the call screen in the family look; "device" in the pairing words; each contact's colour; the fuller Edit contact screen; email and phone numbers in their own groups | Declan's call. An exception to Standard §19.6, as Calculator's was. Build and check everything today's apps do first, then add these before release. The release note says both (§13) |
| **First open is one screen**, then one step that asks Android to make the app the phone and texting app (Talk: both; Phone: phone; Messages: texting; Contacts: none). Step-by-step help shows only if Android's request fails | Standard §5.3 and the layout sheet's page 7; "help appears only if setting it as default fails" (Declan, earlier) |
| **Each contact has their own colour**, used for that contact everywhere: around their photo, on their page, in their texts and on their call screen. A photo and a colour can both be set | Declan, 14 December 2026 (§6) |
| **Editing a contact does more:** photo, colour and every field in one screen (§6.2) | Declan, 14 December 2026 |
| **Email addresses and phone numbers are separate groups**, on the contact's page and in Edit contact (addresses have their own group too) | Declan, 14 December 2026 |
| **Settings icons are Plenty Core's own** (`plenty-ui/ui/icons`), never drawn in the app | Declan, 14 December 2026 |
| Approved earlier and still standing | 8 pinned people (2 rows of 4) on the plain background at the top of Calls, Messages and Contacts. "Needs you" first in Calls. Starred contacts and deletes shared across all four apps (one bin, 30 days, photos come back). Separate filter and sort icons. Archive is a plain button. Mute 1 to 24 hours or until unmuted. Quick replies. One-time codes with Copy and "tidy away after a day". A sound per person or group. Emergency contacts with a red ✱. Birthdays to Plenty Calendar. Lock-screen options inside Notifications. A shared Family contacts group on Plenty Connect. Contacts in groups kept on this phone are never sent |
| **Held, not in the rewrite** | Scam checks for calls and texts (flag, block suspicious, block all unknown), each a setting: still waiting for Declan's go. RCS: not possible for an app outside the phone's own (Android gives RCS only to Google Messages and carrier apps); say so if asked |

## 3. The four apps: what stays the same

| | Talk | Phone | Messages | Contacts |
|---|---|---|---|---|
| Name · home screen | Plenty Talk · Talk | Plenty Phone · Phone | Plenty Messages · Messages | Plenty Contacts · Contacts |
| App ID (`org.plentysoftware.`…) | `talk` | `phone` | `messages` | `contacts` |
| App colour · accent | #13233F · #17A35B | #0E4A4A · #FFD166 | #1E4FB3 · #FFB703 | #C0265E · #FFC23D |
| Bottom bar | Calls / Messages / Contacts | Calls / Contacts | Messages / Contacts | none: group chips under the search |
| Default role | phone and texting | phone | texting | none |
| Icon | `Designs/Plenty Talk.svg` | `plenty-fdroid/brand/icons/phone.svg` | `…/messages.svg` | `…/contacts.svg` |

- **Debug** adds `.debug`. The same release key (alias `plenty-maps`), so each updates in place.
- **Versions:** all four go out together, each `VERSION_CODE` raised. Use the next minor version after the last Kotlin release (0.21.0 if nothing else ships first) unless Declan says otherwise.
- **Icons unchanged**, with the themed one-colour icons kept.
- **Plenty Connect syncs:** contacts (and contact groups), call history (with call notes), texts. **Other ways to sync:** another device by QR code, or a folder.
- **Internet:** only the person's Plenty Connect server, and their own network for device-to-device sync. No other address.

## 4. Today's app against the Standard: every difference and its fix

| # | Where | Today (0.20.4) | The rewrite |
|---|---|---|---|
| 1 | Settings main page | A big "⚙ Settings" title on the plain background, search under it, no header card | Top bar "Settings" with the search bar in it, then the centred header card, then the rows (§7.1) |
| 2 | Settings sub-pages | Only a back arrow in the top bar; header card, then the search bar under it | The page's name and the search bar in the top bar; the header card under it (layout sheet page 5) |
| 3 | Settings rows | No Help or Send feedback rows; "Sharing contact groups" in group 1; no "Look and feel" or "Help and About" labels | The fixed order in §7.1. Sharing contact groups moves inside the Plenty Connect page. Help and Send feedback added |
| 4 | Settings icons | The Kotlin set, with a spiky gear, a palette for Make it yours, a globe for Format and a filled Send feedback | Plenty Core's icons by name (§7.1): `plenty-connect`, `sync`, `data`, `backup`, `bin`, `bell`, `shield`, `palette` (a paintbrush), `accessibility`, `language`, `format` (a ruler), `lock`, `help`, `feedback`, `about`, and the six-tooth `gear` in every top bar |
| 5 | About | Privacy is the first row; "Built on Fossify" credited | Version (tap to copy) · Made by Plenty Software · GPL-3.0 · Source code · What's new · Credits · **Privacy last**. Credits: each crate (§11). No Fossify: none of its code is in the rewrite |
| 6 | Your data | "Contacts copy" (automatic contact backups) sits here | Moves into Backups (§7.2). Your data keeps the shared rows and the app's own formats |
| 7 | Tabs page | "Home is always there", but there's no Home tab. Plenty Contacts shows the page with nothing to change | Words fixed (§7.2). The Tabs page is hidden in Plenty Contacts |
| 8 | Advanced | Settings file, What's stored, Reset all settings | Gone as a page: these are Your data rows, as the Standard says. No real advanced settings are left |
| 9 | Bottom bar | The chosen tab's pill is the accent | A lighter tint of the bar (the layout sheet's look). The accent is never on a bar |
| 10 | Bottom bar | Phone and Messages have 2 tabs | Kept, by Declan's exception (§2) |
| 11 | Messages top bar | Archive and Recycle bin icons beside the cog | A plain **Archive · count** button at the top of the list. The bin lives in Settings. Top bar: Messages · filter · cog |
| 12 | Empty screens | "No calls yet" and "No contacts found" in italics, with a "Create new contact" link | One line and one accent button: "Calls you make and get show here." · Open the dialpad; "Contacts you add show here." · Add a contact |
| 13 | First open | Four pages: Welcome, a privacy page with "I agree, carry on", Bring in a backup?, Join your household server? | One screen (§5.1), then the default-app step (§8) |
| 14 | Make it yours | "Light or dark: Follow phone", a "True black in dark mode" switch, "Theme colour", "Use the Plenty Apps colours" | Plenty Core's Make it yours: Theme (Light, Dark, True black; True black for new installs; Follow phone only while carried over), App colour, Accent, Same colours in every Plenty app. Style, Corners and Spacing kept. Names under the tabs only in Talk, Phone and Messages. No Widgets section (no widgets) |
| 15 | Recycle bin | Its own style: title in the bar, a bin icon to empty, "Deleted texts ›" | Plenty Core's `RecycleBin` (§5.15) |
| 16 | Words | "Move to a new phone", "Sync with your other phone", "Bring in", "Phone storage (not visible by other apps)", "Create new contact", "Phone accounts" | "Transfer between devices", "Sync with another device", "Bring in a copy", "Private contacts (only in Plenty apps)", "Add a contact", "Accounts". Pairing steps say "device" ("Pair a device", "Scan the other device's code", "Waiting for the other device…", "Send to a device nearby") |
| 17 | Groups in Plenty Contacts | The words say "the Groups tab", but nothing in Plenty Contacts opens groups | Group chips under the search in every app's Contacts (§5.6). The words point there: "Make one with + New group in Edit contact or from the chips" |
| 18 | Call screen | Fossify's layout | The family look (§5.11, §5.12) |
| 19 | Dialogs | Sort and "Choose contact" use the shared dialogs already | Keep them shared (`plenty-ui` `Dialog`, `PlentyMenu`, pickers) |

## 5. The screens

**The frame every screen shares:** the top bar in the app colour, edge to edge, curved bottom corners, behind the status bar; rounded cards on the plain background; the bottom bar in the app colour with curved top corners; no light/dark toggle anywhere. Sizes, colours and corners come from `plenty-ui`. Nothing is typed into the app. Phone, Messages and Contacts are the same screens as Talk, in their own colours, without the parts they don't have.

**Speed.** These are the phone's most-used apps. Lists of thousands of calls, texts and contacts scroll smoothly; Calls, Messages and Contacts show their first screen in under half a second from a cold start on the Pixel 9a; an incoming call shows at once, before any lookups finish. Measure each in the checks (§14).

### 5.1 First open (`Designs/20261214 Plenty Talk First open.png`, and Phone, Messages, Contacts)

- The icon, the app's name, and: "[Your calls, texts and contacts / Your calls and contacts / Your texts and contacts / Your contacts] stay on this phone. Nothing is sent anywhere unless you choose Plenty Connect, and there are no ads or tracking."
- **Start fresh** (main, accent) · **Bring in a backup** · **Join Plenty Connect** (outlined) · "Read the privacy policy" (opens `https://apps.plentysoftware.org/privacy/` and stays). Plenty Core's `first_open::one_screen`.
- If this phone already joined Plenty Connect through another Plenty app: "Use Plenty Connect?" with the household's name, one tap.
- Then the default-app step (§8.1). Permissions are asked when first needed, with a plain reason.

### 5.2 Calls (`…Talk Calls.png`, `…Phone Calls.png`)

- **Top bar:** "Calls" · Voicemail (new; Talk's own icon, §12) · filter · cog. Search bar "Search calls".
- **Pinned people:** up to 8, 2 rows of 4, photo or coloured initial (§6), name under it; a "Pin" slot with + while there's room. Tap calls; hold to move or unpin. In Talk, one tap calls or texts per the Tabs setting "Tapping a contact".
- **Needs you** (when Show "Needs you" is on): missed calls not returned (Talk also lists unread texts not replied to), each with call back (or reply) in the accent.
- Then **Today**, **Yesterday**, and by date. Each row: photo or initial, name (count when grouped), direction icon, time and length, the call note if there is one, call back.
- Tap a row: call details. Hold: select (the top bar shows the count and Call, Text, Add note, Block, Delete).
- **Dialpad:** the round accent button above the bar.
- **Empty:** "Calls you make and get show here." · Open the dialpad.

### 5.3 Dialpad (`…Talk Dialpad.png`)

- **Top bar:** back · "Dialpad" · ⋮ (Add to contacts, Send a text, Add a 2-second pause, Add a wait).
- Matching contacts as cards above the number, with the typed digits in bold; "1 more match".
- The number, large, with delete (tap deletes, hold clears). 4 × 3 keys with letters; hold 1 for voicemail, hold 0 for +. Speed dial on hold of 2 to 9. Vibrate and key tones per Settings. "Hide dialpad numbers" hides the digits as typed.
- **Call** (round, accent). With two SIMs, a SIM choice by the rules in today's code (each number's remembered SIM, `remember_sim_*`, this phone's own).

### 5.4 Messages (`…Talk Messages.png`, `…Messages Messages.png`)

- **Top bar:** "Messages" · filter (All, Unread, from contacts, from unknown numbers) · cog. Search bar "Search messages".
- **Pinned people**, then a plain **Archive · count** button at the top right of the list (opens Archived conversations).
- **Conversation rows:** photo or initial, name, the last message (bold when unread, with an accent dot and time), muted bell when muted, a clock line for a scheduled message ("Sends 6:00 pm: …"). A one-time code shows **Copy 482913** in the accent on the row (and on the notification).
- **New conversation:** the round + button.
- **Texting is off** (not the default texting app): today's card, "To send and get texts here, Android needs Talk set as your messaging app…" · **Use Talk for texts**.
- **Empty:** "Texts you send and get show here." · Start a conversation.

### 5.5 A conversation (`…Talk Conversation.png`, `…Messages Conversation.png`)

- **Top bar:** back · photo or initial · name and number · call (Talk only) · ⋮ (Details, Mute, Archive, Block, Delete, Add to contacts, Schedule a message).
- **Bubbles:** theirs in a dark tint of the contact's colour (§6; a neutral grey when automatic), yours in the app colour. Day labels. Delivered and sent status per Settings. Picture messages inline. **Reactions** from iPhones and Google Messages shown on the right message ("Jess loved this"). Scheduled messages show dashed, with "Sends today at 6:00 pm".
- **Quick replies** as chips above the box (the 5 from Settings).
- The box "Text message", attach, **Send** (round, accent). Character count when on. SIM choice when there are two.

### 5.6 Contacts (`…Talk Contacts.png`, `…Contacts Contacts.png`)

- **Top bar:** "Contacts" · filter (which accounts show) · sort · cog. Search bar "Search contacts".
- **Group chips (new):** All · Family · each group · Private, in the top bar under the search. The chosen chip is filled. In Plenty Contacts these do the switching (no bottom bar).
- **Pinned people**, then contacts under letter labels, with photo or coloured initial, name, a red ✱ for emergency contacts, and a short line (group, birthday). A fast-scroll letter strip on the right.
- **Add a contact:** the round + button. **Empty:** "Contacts you add show here." · Add a contact.
- Hold: select (Pin, Share, Add to group, Merge, Delete).

### 5.7 A contact's page (`…Talk Contact.png`, `…Contacts Contact.png`)

- **Top bar:** back · name · pin star · edit · ⋮ (Share by QR code, Send by Wi-Fi, Find duplicates, Block, Delete).
- **Header card:** the photo with a ring in the contact's colour (or their coloured initial), name, chips for group and where it's kept, and **Call · Text · Email · Share** in the contact's colour.
- **Groups, in this order, each its own card:** Phone numbers (number, type, SIM, text button) · Email · Address · Dates (birthday "in Plenty Calendar", other dates) · Work · Website · Relationship · Notes. Empty groups don't show.
- **Calls and texts:** the timeline of every call and text with this person, newest first, with call notes; "See everything with Jess" opens the full timeline (today's `TimelineActivity`).

### 5.8 Edit contact (new) (`…Talk Edit contact.png`, `…Contacts Edit contact.png`): §6.2

### 5.9 Contact colour (new) (`…Talk Contact colour.png`): §6.3

### 5.10 Incoming call (`…Talk Incoming call.png`, `…Phone Incoming call.png`)

- A card at the top with curved bottom corners, in the **contact's colour** (the app colour for unknown callers or when the colour is automatic), text dark or light by contrast: "Incoming call · SIM 1", the photo with a ring, the name, "Mobile · 0412 345 678", and the last call note if there is one.
- **Reply with a text** (quick replies) · **Silence**.
- **Decline** (round red) · **Answer** (round accent), with labels. Slide up to answer, down to decline; **Tap to answer** in Settings makes them plain taps. Spoken names on both.
- **Incoming calls full screen** setting: off shows a heads-up notification with Answer and Decline instead, while the phone is in use.

### 5.11 On a call (`…Talk On a call.png`, `…Phone On a call.png`)

- The same card: photo, name, number, the call's time.
- A 3 × 2 grid of rounded buttons: **Mute** · **Keypad** · **Speaker** (a choice of earpiece, speaker, Bluetooth when connected) · **Hold** · **Add call** · **Merge** (enabled with two calls; then **Swap** and **Manage** for a group call, as today's conference screen). The chosen state is shown by fill and spoken.
- **End call** (round red), labelled.
- The screen turns off at your ear (setting). The ongoing-call notification has Mute, Speaker and End call.

### 5.12 Voicemail (new screen) (`…Talk Voicemail.png`)

- Opens from the Calls top bar (Talk and Phone). **Top bar:** back · "Voicemail" · ⋮ (Voicemail settings). Search bar "Search voicemail".
- **Call voicemail** card: the number and carrier, a round accent call button.
- **Messages** (only where the carrier sends visual voicemail to apps): name, date and length, an unread dot, play (accent) with a progress bar, the words (the carrier's, or "Turned into words on this phone"), **Call back · Text · Delete**. "Turn into words" on messages without words.
- The note: "Messages show here only where your carrier sends them to apps. If yours doesn't, call voicemail to hear them."
- Everything today's `calls/Voicemail.kt` does is kept. Recording calls isn't offered (Android 10 and later allow it only for apps built into the phone).

### 5.13 The default-app step and its help (`…Make it your phone and texting app.png`, `…If Android says no.png`): §8

### 5.14 Settings (§7) (`…Settings main page.png` for all four, `…Talk Settings Calls and dialpad.png`)

### 5.15 Recycle bin (`…Talk Recycle bin.png`)

- Plenty Core's `RecycleBin`: top bar "Recycle bin" with "Search the bin"; header card "Deleted contacts, calls and texts wait here for 30 days. Shared with Phone, Messages and Contacts."; groups Contacts, Calls, Texts; each item with what it is, when it was deleted, the days left, and **Bring it back**; **Empty bin** in red at the bottom behind a Plenty dialog. Contacts come back with their photos (and their colour). The first delete explains the bin once; every delete shows "Moved to the bin · Undo".

### 5.16 Screens kept as today, in the §5 frame

Call details (the grouped calls of one person) · Conference (manage a group call: each person, split off, hang up one) · Archived conversations · Conversation details (people, mute, sound, block) · New conversation (search a contact or type a number; several for a group) · Group contacts (one group's members) · Blocked numbers (list, add, import, export) · a contact's full timeline · a vCard viewer (opens a received .vcf, Add) · Speed dial · Quick replies · the shared Settings pages, Plenty Connect join, Transfer between devices and Sync with another device.

## 6. Contacts: editing and each contact's colour (new)

### 6.1 Each contact's colour

- **What it is:** one colour per contact, chosen by the person, kept even when the contact has a photo. With no colour chosen, it's **automatic**: the colour picked from the name, as today's letter avatars.
- **Where it shows, for that contact only:** the ring around their photo, or their initial's circle, in every list, the pinned row, the dialpad matches and the notification picture; their page's action buttons; their texts (their bubbles in a dark tint of it); their incoming and on-a-call cards. The app colour and accent stay everywhere else: the bars, the main buttons, Settings.
- **Readable:** text on the colour is dark or light, by the same contrast rule `plenty-ui` uses for the accent (4.5:1). Their bubble tint passes 4.5:1 with white text in all three themes.
- **Stored:** Android's contacts have no colour field, so the app keeps it itself, in Plenty Core's store, against the contact's lookup key. When a contact is merged, the colour of the one kept wins. When contacts arrive from another device or a backup and the ids differ, match the way call notes do: by name and numbers, only when exactly one contact fits (Standard §9).
- **Travels with the contact:** in the contact record on Plenty Connect, in Sync with another device and folder sync, in backups and Transfer between devices, and in the app's .vcf export as `X-PLENTY-COLOUR:#E8735A`. Reading a .vcf with it sets the colour. An old Kotlin app leaves the field alone (the server keeps fields an app leaves out).
- **Family contacts:** a colour set on a shared contact is that contact's colour for everyone who has the group.

### 6.2 Edit contact (`Designs/20261214 Plenty Talk Edit contact.png`)

A sub-screen. **Top bar:** back · "Edit contact" (or "New contact") · ⋮ (Fields shown, Delete). **Save** is a full-width accent button at the foot; leaving with changes asks once (Standard §5.3).

1. **Photo:** the photo with a ring in the contact's colour and a camera button. **Change photo** opens the shared picker: Take a photo · Choose a photo. **Remove photo** in red. The photo is cropped to a circle with a simple crop screen (pinch and move).
2. **Colour:** 8 swatches and the colour wheel, the chosen one ticked. The line "Jess's colour shows around her photo, on her page, in her texts and when she calls. Kept with a photo too." **Pick from her photo** (new: offers the photo's main colour). Tapping the wheel opens §6.3.
3. **Name:** First name · Surname · Nickname, then "Title, middle name, suffix, how to say it" for the rest (prefix, middle name, suffix, phonetic first, middle and last). "Start names with surname" decides the order shown.
4. **Phone numbers:** each number with its type (Mobile, Home, Work, Main, Fax, Pager, Other, your own label) and **which SIM** calls and texts use (this phone's own, `remember_sim_*`), remove ✕, **Add a number**.
5. **Email:** each with its type (Home, Work, Other, your own label), **Add an email**.
6. **Address:** each with its type, **Add an address**.
7. **Dates:** Birthday, **Show in Plenty Calendar**, **Add a date** (anniversary and others, each with its label).
8. **More about [name]:** Relationship · Work (company and job title) · Website · Notes. Also, as today: other messaging accounts, and any field the account holds that isn't listed is kept untouched.
9. **Groups:** chips, the ones it's in filled with a tick; **+ New group**.
10. **Calls and texts:** Ringtone · Message sound (a sound per person; the sound per group stays in Notifications) · **Emergency contact** (red ✱, on the lock screen) · **Pinned**.
11. **Kept on:** Your account (Plenty Connect) · This phone · Private (only in Plenty apps) · each DAVx⁵, Google or other account. Change moves the contact.
12. **Delete contact** in red, to the bin with Undo.

Which fields show is today's "Contact fields shown" setting; the default shows all the groups above that have something in them, plus Name, Phone numbers and Email.

### 6.3 Choose a colour (`Designs/20261214 Plenty Talk Contact colour.png`)

A Plenty dialog: "[Name]'s colour", one line, a preview (the photo with its ring, the initial on the colour, and one of their texts in the tint), 12 swatches, **Colour wheel** (the shared colour wheel from Make it yours), **Pick from her photo**, **Back to automatic**, then Cancel (outlined) and **Use** (accent).

## 7. Settings

### 7.1 The main page (`Designs/20261214 Plenty Talk Settings main page.png`, and Phone, Messages, Contacts)

Built by `plenty-ui`'s shared main page in the fixed order. Top bar: back, "Settings", "Search settings". Then the header card: an accent tile with the app's glyph (phone for Talk and Phone, message for Messages, person for Contacts), the home-screen name, and "Calls, texts and contacts, how they sync and how they look" (Phone: "Calls and contacts…"; Messages: "Texts and contacts…"; Contacts: "Your contacts and groups, where they sync and how they look"). No words under rows; accent icons by Plenty Core name; › on rows that open a page.

1. **Plenty Connect** (`plenty-connect`) · **Other ways to sync** (`sync`)
2. **Your data** (`data`) · **Backups** (`backup`) · **Recycle bin** (`bin`)
3. **[Talk / Phone / Messages / Contacts]** (label): **Tabs** (`home`; not in Contacts) · **Calls and dialpad** (`call`; Talk, Phone) · **Voicemail** (Talk's own icon; Talk, Phone) · **Messages** (`message`; Talk, Messages) · **Contacts** (`person`) · **Blocking** (`block`) · **Accounts** (Talk's own two-person icon)
4. **Notifications** (`bell`)
5. **Permissions** (`shield`)
6. **Look and feel** (label): **Make it yours** (`palette`) · **Accessibility** (`accessibility`) · **Language and region** (`language`) · **Format** (`format`)
7. **Privacy and security** (`lock`)
8. ~~Advanced~~: none (§4 #8)
9. **Help and About** (label): **Help** (`help`) · **Send feedback** (`feedback`) · **About** (`about`)

### 7.2 The app's own pages

Every page opens with the header card (icon, name, one line). Rows, values and defaults are today's; keys stay exactly as today so imported settings files keep working (`TalkSettingsFiles.kt`, Fossify Phone's `Config.kt`, Messages' and Contacts' configs). Read each key and default from the code into `docs/REWRITE.md`.

**Tabs** · "Which tabs show, where the app opens and what tapping someone does"
- Show the Calls tab · Show the Messages tab · Show the Contacts tab (switches, only the app's own tabs; at least one stays on). Line: "Turn a tab off if you use another app for it."
- Open the app on (`talk_start_tab`) · Tapping a contact (Opens their page / Calls / Texts).
- Note: "Pin up to 8 people with the + at the top of Calls, Messages or Contacts. Hold someone to move or unpin them."

**Calls and dialpad** (`Designs/20261214 Plenty Talk Settings Calls and dialpad.png`) · "How calls look and behave, and the dialpad"
- Default app: **Phone app** (This app / Not this app, ⓘ, opens the default request).
- Calls: Show "Needs you" (on) · Group calls from the same person (on, `group_subsequent_calls`) · Ask before calling (off) · Turn the screen off at your ear (on, `disable_proximity_sensor` false) · Tap to answer (off, `disable_swipe_to_answer`) · Incoming calls full screen (off, `always_show_fullscreen`) · Calling accounts.
- Dialpad: Speed dial · Open the dialpad when the app opens (off, `open_dial_pad_at_launch`) · Hide dialpad numbers (off) · Vibrate on key press (on, `dialpad_vibration`) · Key tones (on, `dialpad_beeps`).
- Call history: Export call history · **Clear call history** (red; calls go to the bin).

**Voicemail** · "Your voicemail number and messages"
- Voicemail number (from the carrier, editable) · Call voicemail · Carrier's voicemail settings · Turn messages into words (on this phone; nothing is sent).

**Messages** · "How texts and picture messages are sent, archived and deleted"
- Default app: **Texting app** (ⓘ).
- Sending: Quick replies (5) · Show character count · Use simple characters · Enter key sends · Delivery reports · Send long texts as picture messages · Send group texts as picture messages · As big as my carrier allows (on, `mms_carrier_max`) · Scheduled messages.
- Codes: Copy button for codes (on, `copy_codes`) · Tidy away codes after a day (off, `delete_codes`).
- Keeping: Keep chats archived · Use the recycle bin · App lock for messages (as today).

**Contacts** · "Which contacts show, how they're listed and what happens when you tap one"
- Contacts to show · Contact fields shown · Merge duplicate contacts · Show private contacts · Start names with surname · Format phone numbers.
- People: Emergency contacts · Birthdays in Plenty Calendar · Find duplicates (merge into one; the rest go to the bin).
- The list: Only contacts with numbers · Show contact photos · Show numbers in the list.

**Blocking** · "Numbers and words you never want to hear from"
- Blocked numbers: Block a number · Block numbers not in contacts · Block hidden numbers · Silence unknown callers (Talk, Phone; they still reach voicemail and history). The note when not the default app: "Android only lets the default phone or texting app block numbers…"
- Blocked words (Talk, Messages): Block a word.
- Import and export the blocked list (as today).

**Accounts** · "Where your contacts, calls and texts are kept in step"
- Recommended: Plenty Connect (status ›).
- DAVx⁵: Open DAVx⁵ / Get DAVx⁵.
- Other accounts: a switch per account (This phone, Google, each DAVx⁵ account) for what shows; per-type switches where an account syncs more than one kind; Add an account · Phone's sync settings. Note: "Turn an account off to hide its contacts here. The account itself keeps syncing in its own app."

### 7.3 The shared pages, as they apply here

- **Plenty Connect:** join, status, what this app syncs (Contacts, Call history, Texts; per app), Sync now, Resync, the server's reasons when it keeps something back (today's `TalkSync.summary`), and **Sharing contact groups** (each group: private, household, or chosen people with can edit or view only; groups kept on this phone are never sent).
- **Other ways to sync:** Sync with another device (QR pairing, 6-digit code, encrypted, files travel) · Sync through a folder. Phone sync of calls and texts waits until the app is the default phone and texting app (Android only lets that app write them): say so on the page.
- **Your data:** Choose what to export · Choose what to import (tick boxes: **Call history · Texts · Contacts · Settings · Plenty Connect details**, only the kinds the app has) · **Transfer between devices** (Take a copy · Bring in a copy) · the app's own formats (Export or import contacts as .vcf, call history as .json, texts as .json) · On this phone: What's stored · Reset all settings (red).
- **Backups:** Back up now · Back up every day (or weekly) · Password for backups · Where backups go: Folder · a locked copy on Plenty Connect (8 MB or less). **Contacts copy** (moved from Your data): Back up contacts automatically, its folder, how often and how many kept, as today.
- **Recycle bin:** §5.15.
- **Notifications:** On the lock screen (Sender and message / Sender only / Nothing) · Sounds for people and groups · Muted conversations · then Android's Notification settings, last.
- **Permissions:** Notifications · Contacts · Phone · Texts · Camera · Alarms and reminders (scheduled messages) · Phone app / Texting app, each Allowed or Not allowed with a plain reason; **Set as default**; App permissions.
- **Make it yours:** §4 #14.
- **Accessibility · Language and region · Format:** shared. Phone numbers are formatted by the region.
- **Privacy and security:** App lock · Hide from screenshots · Our promise.
- **Help:** the repo's `#help`. **Send feedback:** shared. **About:** §4 #5.

## 8. Being the phone's default phone and texting app

### 8.1 The default-app step (`Designs/20261214 Plenty Talk Make it your phone and texting app.png`)

- After first open. Talk: "Make Talk your phone and texting app?" with three lines (Phone app; Texting app; "Android asks you twice, once for each. You can change it back any time in your phone's settings."). Phone and Messages ask for their one role in the same shape.
- **Make it my phone and texting app** (accent) asks Android through the shell's role request (`RoleManager` `ROLE_DIALER`, then `ROLE_SMS`). **Not now** carries on; the Calls and Messages tabs then show today's "Texting is off" / phone card with the same button.
- Plenty Contacts has no step.

### 8.2 If Android says no (`Designs/20261214 Plenty Talk If Android says no.png`)

Shown only when the request returns without the role. A sub-screen "Set Talk as default": "Android didn't make the change. Some phones skip the question. You can do it yourself in a minute." Steps: open **Apps**, then **Default apps** · **Phone app** › Talk · **SMS app** › Talk · come back (the app checks again by itself on return). **Open default apps** (opens Android's default apps page) · Not now.

### 8.3 What the roles need (the shell; Standard §17 "The shell")

- **Phone:** the in-call service (calls ring here and show §5.10 and §5.11), the call-screening service (blocking, Silence unknown callers), the dial and call intents (`tel:`, `DIAL`, `CALL`), the ongoing and incoming call notifications, the full-screen incoming call, the proximity wake lock, audio routing. Missed calls: today's app shows them in Calls and "Needs you"; check whether Android expects the default phone app to post the missed-call notification itself (`ACTION_SHOW_MISSED_CALLS_NOTIFICATION`) and, if so, ask Declan before adding it (§15).
- **Texting:** receiving SMS and MMS (`SMS_DELIVER`, `WAP_PUSH_DELIVER`), sending (and the headless respond-via-message service for quick replies from the call screen), `sms:`, `smsto:`, `mms:`, `mmsto:` and share intents, delivery and sent reports, scheduled messages through exact alarms, reboot and time-change rescheduling, direct reply and mark as read from the notification, the one-time-code Copy action, the code sweep after a day.
- **Contacts:** the intents other apps use (view, insert, edit, insert-or-edit, pick, `QUICK_CONTACT`, `SHOW_OR_CREATE_CONTACT`, vCard view), the private-contacts provider shared by the four apps (signature-protected), automatic contact backups.
- Each entry point hands straight to Rust. The smallest class that satisfies each role (Plenty Core plan §2).

## 9. Data: what's kept, what syncs, the takeover, import and export

### 9.1 What's kept on the phone today (read once by the takeover, checked, moved into Plenty Core's store)

| Where | Holds | Rewrite |
|---|---|---|
| Android's contacts, call log, SMS and MMS | contacts and photos, calls, texts | Stay where they are: Android's own stores, read and written through the shell. Nothing to move |
| Private contacts (the shared commons contacts provider, signature-protected) | contacts kept only in Plenty apps, with photos | Read and moved into Plenty Core's store, still shared by all four apps on the phone |
| Main settings file (Fossify Phone, Messages and Contacts configs, `PlentySettingsFile.MAIN_FILE`) | the settings in §7, with today's keys | Settings: yes. `remember_sim_*` is this phone's own (`phoneOnly`) |
| `plenty_call_extras` (`anyKeys`) | call notes, one entry per call, matched by time and number | Yes. Today's matching rules exactly (`CallExtras.plan` / `refresh`): a note waits, kept, until its call turns up; two calls at the same moment with an old note without a number are not guessed |
| `plenty_message_extras` | `copy_codes`, `delete_codes`, `mms_carrier_max`, `quick_replies`; `muted`, `sounds` | Yes; `muted` and `sounds` are this phone's own (`phoneOnly`) |
| `plenty_contact_groups` | `shares`: how each group is shared on Plenty Connect | Yes |
| Talk backups prefs (`TalkBackup.PREFS`) | `daily`; the folder and last result (this phone's own) | Yes |
| `plenty_voicemail` | transcripts made on the phone | Yes, this phone's own |
| Shared bin entries | deleted contacts (with photos), calls, texts | Plenty Core's bin takeover; keep their kinds so old entries can be brought back |
| Starred contacts | pinned people (Android's starred flag) | Unchanged: pinning stars the contact, shared with every contacts app |
| New | each contact's colour (§6.1) | Plenty Core's store |

### 9.2 What syncs (Plenty Connect, Sync with another device, folder): unchanged records

- Collections **`contacts`**, **`groups`** (contact groups), **`calls`** (with call notes), **`messages`**. The record shapes and ids are today's (`TalkSync.kt`, `TalkRestore.kt`, `TalkRecords.kt`, `TalkPhoneSync.kt`): read them from the code and real server records, and keep them exactly (Standard §19 rule 1, Plenty Core guide §17 step 3).
- **New field:** `colour` on a contact record, `"#RRGGBB"` or `null` for automatic. Old apps leave it alone.
- Contacts in groups kept on this phone are never sent. Phone sync of calls and texts waits until the app holds both roles.
- The server's per-record reasons are shown, naming the contact, call or text and how many more (`TalkSync.summary`).
- Family contacts: the household's group, kept in step both ways.

### 9.3 Import and export

- **Backup and Transfer between devices:** the same .zip as today (`contacts.vcf`, `calls.json`, `texts.json`), locked when a password is set. Old files must come into the new apps, and new files into 0.20.4 (Plenty Core guide §17 step 10).
- **Contacts:** vCard 2.1, 3.0 and 4.0 in; 4.0 out (as today), with photos, plus `X-PLENTY-COLOUR`. **Call history** and **texts:** today's JSON both ways. **Blocked numbers:** today's import and export.
- **Settings:** the shared readable JSON, today's keys and rules (`talk_start_tab` is empty or a tab name).
- Every import is checked, never crashes, skips what's already there, and says what it added.

## 10. Inventory: the definition of done

Copy this into `docs/REWRITE.md` with every setting's key and default from the code, and tick each against all four apps.

**Screens:** first open · the default-app step · its help · Calls · Dialpad · call details · Messages · a conversation · New conversation · Archived conversations · Conversation details · Contacts (with chips) · a contact's page · the full timeline · Edit contact · New contact · contact colour · Group contacts · vCard viewer · incoming call (full screen and heads-up) · on a call · conference · Voicemail · Blocked numbers · Speed dial · Quick replies · Settings and every page in §7 · Recycle bin, in each of the four apps where it applies.

**Features (from the website listing, checked against the code):**
- [ ] Tabs: Talk three, Phone and Messages two, Contacts none; turn tabs off; open on a tab
- [ ] Pinned people: up to 8, one tap to call or text, starred everywhere
- [ ] Needs you: missed calls and unread texts not yet answered, first
- [ ] Calls: full dialler, speed dial, call back, text, call details, blocking, a note on any call, Silence unknown callers (still reach voicemail and history)
- [ ] Voicemail: call it, its settings, visual voicemail play, words from the carrier or made on the phone
- [ ] Messages: texts and picture messages, archive, recycle bin, scheduled messages, app lock, mute 1 to 24 hours or until unmuted, quick replies (conversation and notification), Copy for one-time codes and tidy after a day, a sound per person or group, reactions from iPhones and Google Messages on the right message, picture messages as big as the carrier allows
- [ ] Contacts: every account in one list, private contacts, groups, emergency contacts with a red ✱, Find duplicates (merge; the rest to the bin), every call and text with someone in one timeline, birthdays in Plenty Calendar
- [ ] Groups: make groups, text or email a whole group, share a group with the household
- [ ] Family contacts on Plenty Connect, both ways
- [ ] Recycle bin: contacts (with photos), calls and texts, 30 days, one bin for all four apps
- [ ] Share by QR code; bigger things over Wi-Fi, encrypted
- [ ] Plenty Connect; Sync with another device; sync through a folder
- [ ] Your data: choose what to export or import; Transfer between devices
- [ ] Backups, with the contacts copy
- [ ] Send feedback; for tinkerers: settings as readable JSON, What's stored
- [ ] The shared look, connect and privacy pieces (Standard §8 to §11)
- [ ] Default phone and texting roles, with the help screen
- [ ] **New:** Voicemail screen · group chips · the call screen's family look · "device" in pairing words · each contact's colour · the fuller Edit contact · email, address and phone numbers as separate groups · "Pick from her photo" and "Back to automatic"

**Permissions (as today, each on the Permissions page with a reason):** contacts (read, write), phone (state, call, answer, call log read and write, manage own calls), SMS and MMS (read, receive, send, write), notifications, full-screen intent, exact alarms, foreground service, wake lock, vibrate, audio settings, record audio (voicemail words only, if the crate needs it; otherwise drop it), camera (QR pairing and contact photos), accounts (read), fingerprint (app lock), boot completed. Drop any the rewrite doesn't use, and say which.

**Notifications:** incoming call (full screen or heads-up), ongoing call, received texts (one channel per conversation where a sound is set, a muted channel, a channel per person or group sound), one-time code with Copy, direct reply and mark as read, scheduled message failed, backups.

**Shortcuts (keep ids so pinned ones keep working):** the dialpad (`launch_dialpad`); a conversation (its thread id); a contact (today's id). **Widgets and tiles:** none today.

## 11. Crates and the shell

Candidates only. Test each on the Pixel 9a, run `cargo deny`, confirm each licence fits GPL-3.0, credit each in About and the README, and name them in the outline.

| Job | Candidate | Notes |
|---|---|---|
| Phone numbers (format, match, region) | `phonenumber` (a Rust port of libphonenumber's rules) | Check its metadata is current and matching is fast enough for the dialpad. Matching a call to a contact must be quick across thousands of contacts: build an index at start |
| vCard in and out | our own code, or a vCard crate if one fits | 2.1, 3.0, 4.0 in; 4.0 out (as today); photos; unknown fields kept |
| MMS: building and reading messages | our own code | The MMS message format is a published standard; sending and receiving go through the shell (Android's SMS manager) |
| Picture messages shrunk to the carrier's size | `image` | Pure Rust |
| Voicemail words on the phone | the Whisper crate Voice Recorder chooses (`whisper-rs` wraps C++: say so in the outline) | One crate for the family |
| A photo's main colour | our own code | Small |
| QR codes, encryption, sync, backup, store, dates | Plenty Core (`plenty-sync`, `plenty-backup`, `plenty-store`, `jiff`) | Use what Plenty Core has (rule 9) |
| Contacts, call log, SMS and MMS stores, roles, calls, notifications, alarms | the shell (Kotlin), handing straight to Rust | Standard §17 "The shell" |

What today's app leans on, and what replaces it: libphonenumber → `phonenumber`; ez-vcard (contacts export and import) → our own vCard code; EventBus → our own Rust; Fossify MMS library → our own MMS code and the shell; IndicatorFastScroll → `plenty-ui`'s fast-scroll letters; AutoFitTextView → `plenty-ui` text sizing; the Fossify Commons fork → Plenty Core.

## 12. For Plenty Core and the Plenty Connect chat

**Plenty Core first (Standard §17 rule 9), because other apps need them too:**
1. `plenty-ui` **group chips in the top bar** that scroll sideways, the chosen one filled (Wallet and Contacts).
2. `plenty-ui` **pinned row**: up to 8 people or things, 2 rows of 4, with an add slot, hold to move.
3. `plenty-ui` **a person's picture**: photo or initial, a ring or fill in a given colour, sized for lists, the pinned row, headers and call cards, with the dark-or-light text rule.
4. `plenty-ui` **the shared colour wheel** as a dialog any app can open (Make it yours already has one).
5. `plenty-ui` **a fast-scroll letter strip** for long lists.
6. `plenty-ui` **the call screen pieces**: the round red End call and Decline (the exception in §2), the 3 × 2 call button grid with on and off states.
7. `plenty-ui` **icons**: voicemail, two people (Accounts), dialpad, add call, merge, swap, speaker, mute, hold, end call, archive (as an outline), camera, note. Draw them once in Plenty Core's style.
8. `plenty-shell`: the default phone and texting roles, in-call and call-screening services, SMS and MMS receive and send, the contacts, call-log and SMS stores, the respond-via-message service, exact alarms for scheduled messages.
9. "Device" in the pairing steps (`words/core.json`): "Pair a device", "Scan the other device's code", "Waiting for the other device…", "Send to a device nearby".

**For the Plenty Connect chat** (it owns the Standard, the layout sheet and the listings):
1. Standard §5.1 and the layout sheet: the Talk family's bottom bars (Phone and Messages two tabs, Contacts none, Talk two or three as tabs are turned off). Page 3's family table gains them.
2. Standard §5.1 "Destructive actions": the call screen's round red End call and Decline are an agreed exception.
3. Standard §18: Talk's, Phone's, Messages' and Contacts' accents (#17A35B, #FFD166, #FFB703, #FFC23D) and bars, instead of "from `res/values`" and "see the repo's `CLAUDE.md`".
4. Standard §19.6: Declan's exception for the Talk family (new features in the rewrite release).
5. The server: contact records gain `colour` (`"#RRGGBB"` or `null`). The server already keeps fields it doesn't know; the web page's contact view could show the colour around the picture. No collection or endpoint changes.
6. `apps.py` and the website listing: add the Voicemail screen, group chips, each contact's colour and the fuller Edit contact to the four apps' feature lists at release.

## 13. Order of work

1. **Outline** to Declan (inventory, shell, `plenty-ui` gaps, crates, order, time); wait for go.
2. **Plenty Core gaps** in §12 first, each with tests, in a new Plenty Core release.
3. **The shell:** roles, call and texting services, stores (§8.3). Prove them early on the Pixel 9a: a call rings, answers and ends; a text arrives and sends; a picture message arrives.
4. **Records and store:** the four collections exactly as today, compared with real server records.
5. **The takeover reader** (§9.1), with tests against real 0.20.4 data.
6. **Logic:** phone numbers and matching, call grouping, Needs you, call notes, the timeline, MMS, scheduled messages, codes, blocking, duplicates, groups and sharing, voicemail.
7. **Screens:** Calls, Dialpad, the call screens, Messages, a conversation, Contacts, a contact's page, the rest of §5.16, checked side by side with today's screenshots in all six variants.
8. **Settings**, every page in §7.
9. **Data:** export and import both ways, Backups with the contacts copy, Transfer between devices, sync.
10. **Check against the inventory (§10)** with every check green, before anything new.
11. **The new parts:** Voicemail screen, group chips, the call screen look, device words, each contact's colour, Edit contact, separate groups.
12. **Release** when every check passes. Release note: "Rewritten in Rust on Plenty Core. Everything is where it was, plus: a Voicemail screen, group chips in Contacts, a clearer call screen, and a colour of your own for each contact, with a fuller Edit contact." Then the wrap-up, STATUS and the card.

## 14. Checks

- **Unit tests** for every piece of logic: phone-number formatting and matching (with Australian and overseas numbers), call grouping and Needs you, call-note matching (today's cases, including the two known ones), MMS building and reading, code detection, blocking rules, duplicates and merging, group sharing rules, colour contrast and matching on arrival, the takeover, every import and export (old files in, new files read by 0.20.4's rules).
- **Build and screens:** all four apps, all six variants (phone, small phone, tablet, sideways, large text, dim dark). Read every screenshot, because this is each app's first release on Plenty Core.
- **Household check**, debug and release, for all four apps: an old phone's contacts, groups, calls with notes and texts come back; a work phone's stay its own.
- **Takeover test:** install 0.20.4 of all four, fill them (contacts with photos, private contacts, groups and shares, starred, calls with notes, texts and picture messages, archived and muted conversations, sounds, quick replies, scheduled messages, blocked numbers and words, bin items, settings changed, backups set); update; everything is there, on the right screens.
- **Mixed household:** the Rust apps with the family still on Kotlin, and the server old and new. A colour set in the Rust app survives an edit in the Kotlin app.
- **Speed (on the Pixel 9a):** cold start to the first screen under half a second; the incoming call shows at once; a 5,000-row list scrolls smoothly; dialpad matches as each digit is typed.
- **Accessibility:** every icon and key spoken; 48dp targets; contrast in all three themes, including text on every swatch and on every bubble tint; largest text with nothing cut off; the call screen works with TalkBack.

## 15. Still open

- **Missed-call notifications** (§8.3): whether the default phone app must post its own; if so, ask Declan before adding (it isn't in today's app).
- **"Pick from her photo" and "Back to automatic"** were added by the design chat and kept by Declan's "everything else is perfect"; drop either if he says so.
- **The 8 swatches and 12 dialog colours** in the pictures are a starting set; Declan can change them.
- **Record audio:** keep only if the voicemail words crate needs it.
- **Scam checks:** still held for Declan's go, not in the rewrite.

## 16. Pictures and where the files go

**Declan puts these in the inbox:**
- This handover → `/srv/plenty-inbox/4-Apps/Talk/Handovers/`
- The pictures → `/srv/plenty-inbox/4-Apps/Talk/Designs/`
- `20261212 Plenty Talk rewrite handover 1.1.0.md` → `/srv/plenty-inbox/9-Old/`

Claude Code then updates the card (`4-Apps/Talk/README.md`) and adds a line to `Inbox-log.md`.

**The pictures** (390 px wide at 2×, true black theme):

| Picture | Shows |
|---|---|
| `20261214 Plenty Talk First open.png` | First open, one screen (§5.1) |
| `20261214 Plenty Talk Make it your phone and texting app.png` | The default-app step (§8.1) |
| `20261214 Plenty Talk If Android says no.png` | Its help (§8.2) |
| `20261214 Plenty Talk Calls.png` | Calls: pinned, Needs you, a call note, the voicemail icon (§5.2) |
| `20261214 Plenty Talk Messages.png` | Messages: the Archive button, a code with Copy, muted, scheduled (§5.4) |
| `20261214 Plenty Talk Contacts.png` | Contacts with group chips and a red ✱ (§5.6) |
| `20261214 Plenty Talk Conversation.png` | A conversation: reaction, picture, scheduled, quick replies, her colour's tint (§5.5) |
| `20261214 Plenty Talk Contact.png` | A contact's page: photo ring, separate groups, the timeline (§5.7) |
| `20261214 Plenty Talk Edit contact.png` | Edit contact (§6.2) |
| `20261214 Plenty Talk Contact colour.png` | Choose a colour (§6.3) |
| `20261214 Plenty Talk Dialpad.png` | Dialpad with a match (§5.3) |
| `20261214 Plenty Talk Incoming call.png` | Incoming call in the contact's colour (§5.10) |
| `20261214 Plenty Talk On a call.png` | On a call (§5.11) |
| `20261214 Plenty Talk Voicemail.png` | The new Voicemail screen (§5.12) |
| `20261214 Plenty Talk Settings main page.png` | Settings in the fixed order with Plenty Core's icons (§7.1) |
| `20261214 Plenty Talk Settings Calls and dialpad.png` | A sub-page: header card, switches, values, short lines (§7.2) |
| `20261214 Plenty Talk Recycle bin.png` | The bin in the sub-page style (§5.15) |
| `20261214 Plenty Phone First open.png` · `…Calls.png` · `…Incoming call.png` · `…On a call.png` · `…Settings main page.png` | Plenty Phone in its colours, two tabs |
| `20261214 Plenty Messages First open.png` · `…Messages.png` · `…Conversation.png` · `…Settings main page.png` | Plenty Messages in its colours, two tabs |
| `20261214 Plenty Contacts First open.png` · `…Contacts.png` · `…Contact.png` · `…Edit contact.png` · `…Settings main page.png` | Plenty Contacts in its colours, no bottom bar |

The live design canvas these came from is Declan's, in Claude ("Plenty Talk design").
