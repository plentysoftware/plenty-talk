**Plenty Talk, Phone, Messages and Contacts 0.24.9 (beta): onto Plenty Core 0.34.7**

All four apps update together, in place. Your contacts, calls and texts stay where they always were, in Android's own lists.

**Fixed**
- **Delete the conversation asks once and goes away.** Tapping Delete twice could leave a question on screen that Back didn't close. The question now sits over everything, the page under it can't be tapped through it, and Back closes it.

**New**
- **Share on a contact's card:** Share with a QR code, or Share somewhere else (the contact as a card file). Call, Text, Email and Share sit under the name.
- **When a screenshot is blocked, the app says why,** with Keep screenshots blocked, Turn screenshots on, and Do not show again.
- **Joining Plenty Connect says how far it's got:** "1,240 of 5,120 brought in".
- **Quick replies scroll sideways** in a strip, so they never run off the screen at large text sizes.

**Changed**
- Deleting thousands at once (contacts, calls, conversations) uses Plenty Core's shared way of doing it: the message updates as it goes and ends with how many went.
- Back always goes back up the pages you came through, never round in a loop (Plenty Core's page stack). "It's been a while" and scheduled texts set their reminders through Plenty Core too.
- Built with Rust 1.101.0, pinned, so every build is the same.
