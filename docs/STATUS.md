# Plenty Talk, Phone, Messages and Contacts: status

## Version

0.21.0 (beta), the Rust rewrite on Plenty Core, on branch `rust` (part A, laptop). `main` is still 0.20.4 (Kotlin). Plenty Core pieces on Core's branch `talk-core`.

## Where it's at (16 December 2026)

- Pass 1 done: the outline, `docs/handovers/20261216 Plenty Talk Rust outline 1.0.0.md` (also in the inbox). Versions 0.21.0, codes Talk 25, Phone 23, Messages 23, Contacts 23.
- Pass 2 done: the engine `crates/talk` (69 tests): settings keys, Plenty Connect records, call notes (`CallExtras` case for case), message extras, group sharing, takeover rows (private contacts, Messages' database), `calls.json` and `texts.json` byte for byte, vCard, numbers, codes, reactions, colours, grouping and Needs you, duplicates, the call bar, scam checks. Vectors in `crates/talk/tests/vectors/`.
- Pass 3 pushed: Core `talk-core` 797baff (shell: `telecom`, `texting`, `rows`, `jcall`, `contacts` write; Java `PlentyTelecom`, `PlentyInCall`, `PlentyScreening`, `PlentyRoles`, `PlentySms`, `PlentySmsIn`, `PlentyRespond`, `PlentyRows`, `PlentyTalkHome`; one `telecom` hook in `app_hooks!`; `plenty-ui` `ui/people.slint`, `people.rs`, 12 icons; sample compiles them). Core Check result not yet read.
- **PAUSED 16 Dec (laptop down to two helpers), mid pass 4.** WIP commit, `[skip ci]`, not built. Done in pass 4 so far: `plenty-core` submodule on `talk-core`; `crates/logic` (`words`, `rows`, `kept`, `takeover`, `answers`; `pages` not written yet, so it doesn't build).
- **Next on resume:** read Core Check for 797baff and fix it; write `crates/logic/src/pages.rs` (Settings via `plenty_ui::settings::main` and the apps' own pages); run nothing locally but the engine's tests; then `crates/app` (Slint screens, `android.rs` with `android_main` and hooks incl. `telecom`), `android/` (four flavours, manifests with the roles' services, `proguard-rules.pro`), `build.yml` (logic, app, Android), `release.yml`, `screens.yml`/`household.yml` building the Rust app; `gradle.properties` to 0.21.0 (25/23/23/23); merge Core's newest main into `talk-core`.

## Decisions made for Declan

- 16 Dec, Declan's request: during a call, opening Talk, Messages or Contacts opens the app normally, with a call bar pinned on top (name, time, Mute, Speaker, End; tap for the call screen). Back to Talk leaves the call running. Ringing still shows full screen. Talk's own call shortcuts on a call ask Add call, Swap or Cancel.
- 16 Dec, Declan's request (answer 12): scam call and text checks on the phone, under Going online (on, weekly over Wi-Fi), Not a scam per number, Send scam numbers to voicemail (off). No free list covers Australia; built with the US FTC Do Not Call data (public domain), the person's own reports (synced) and pattern checks. A household list on Plenty Connect suggested for later.
- 16 Dec: one Rust library for all four apps; it knows which app it is from the package name.
- 16 Dec: missed-call notifications are posted by the app once it's the default phone app (Android stops posting its own then), with Call back and Text.
- 16 Dec: the Rust app keeps answering today's `<package>.family` methods, so a Kotlin 0.20.4 family member keeps its private contacts while the four update one at a time.
- 16 Dec: phone numbers use today's rule (the last nine digits) and our own Australian formatting, not the `phonenumber` crate (big metadata, not needed for today's matching).
- 16 Dec: voicemail words stay with the phone's own speech engine as today; no Whisper, so no record-audio permission.

## Held

- Nothing new. Scam checks were held in the handover; Declan's answer 12 (16 Dec) now says build them.

## Questions for Declan (only where Talk differs)

- Missed-call notifications (built as above).
- The scam list source (built with the FTC list; confirm, or name another).
- Mixed families' private contacts (built as above).

## Part B checks (the Pixel, later)

- On a call on speaker: open a conversation, read it, open a contact, get back to the call from the call bar.
- Scam checks: a number on the test list rings as "Potential scam"; Not a scam clears it; a test text with a scam link shows "Suspicious".
- Declan sets Talk as default himself (answer 15), with his second number or a chosen friend; no reading his own conversations or contacts.
