**Plenty Talk, Phone, Messages and Contacts 0.21.0 (beta): rewritten in Rust on Plenty Core**

All four apps update together, in place. Your settings, call notes, private contacts, archived conversations, drafts and the recycle bin come across by themselves the first time each one opens. Your contacts, calls and texts stay where they always were, in Android's own lists.

This beta has been through GitHub's checks (every screen of all four apps on an emulator, and joined to a test Plenty Connect household), but it hasn't been checked on a real phone yet: that comes next, and fixes follow in 0.21.x. Calls, the call bar, picture messages, voicemail, pairing two phones and scheduled texts are the parts most worth a look. If anything goes wrong, a backup made first (Settings › Backups) keeps you safe.

**New**
- **Use the app during a call.** Opening Talk (or Phone, Messages or Contacts) while you're on a call no longer jumps to the call screen. A call bar sits at the top with Mute, Speaker and End; tap it for the full call screen, and **Back to Talk** leaves the call running. If you tap Call while already on one, it asks: Add call, Swap or Cancel. An incoming call still rings full screen.
- **Scam checks, on the phone.** Incoming calls and texts are checked against the patterns scammers use (one-ring numbers on international networks, a number made to look like your own, a text with a link and scam wording) and the numbers you've marked **This is a scam**. Mark any number **Not a scam**. **Send scam numbers to voicemail** is there if you want it (off to start). Numbers are never sent anywhere for this. There's no downloaded scam list: no free list covers Australian numbers, so that download is off. Your scam reports sync through Plenty Connect from its next update; until then they stay on the phone (and go to a paired phone), and contacts, calls and texts sync as before.
- **Missed-call notifications** with Call back and Text, now that Talk is the phone app that has to post them.
- **A colour for each person,** from a wheel or picked from their photo. It shows round their photo, on their page, in their texts and when they call, and travels with the contact.
- **Voicemail turned into words on the phone,** for carriers with visual voicemail: one download of the speech model (about 80 MB, from FUTO) after you say yes. Nothing you hear is sent anywhere.
- **Pair with another device** by QR code, the six digits checked on both, then contacts, call history (with notes) and texts stay in step every 15 minutes over your own Wi-Fi, encrypted.
- **Backups** daily or weekly, keeping as many as you choose, and locked with a password if you like.
- **Back from 0.20.4, rebuilt:** scheduled texts (yours from 0.20.4 still send), emergency contacts with a red ✱, Find duplicates and merge, birthdays in Plenty Calendar, a ringtone for each person, a message sound for a person or a contact group, muting for 1 to 24 hours, sharing a contact by QR code, App lock and Hide from screenshots, the SIM you chose for each number, and the household's **Family** contacts group: the contacts your household shares on Plenty Connect (and the contact groups people share with you) kept as private contacts, changes going both ways where you're allowed to edit.
- First open is one screen, then one step to make it your phone and texting app. Settings, the recycle bin and Your data look and work like every Plenty app, with Make it yours, Accessibility, Language and region, Format, Permissions and About.

**Still here**
- Pinned people, Needs you, the dialler and speed dial, call notes, hold, merge and swap, blocking and Silence unknown callers.
- Texts and picture messages, archive, quick replies, the Copy button for one-time codes, reactions from iPhones and Google Messages, picture messages as big as your carrier allows.
- Every account in one list, private contacts shared between the four apps (and kept in step on Plenty Connect and your other phone, as before), the 30-day recycle bin, Plenty Connect and sync through a folder.

Needs Android 8.0 or newer. App 0.21.0 · Plenty Core 0.31.1.
