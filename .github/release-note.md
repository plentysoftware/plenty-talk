**Plenty Talk, Phone, Messages and Contacts 0.24.9 (beta): the new look begins**

All four apps update together, in place. Your contacts, calls and texts stay where they always were, in Android's own lists.

**Fixed**
- **App lock locks again** after the time you chose away from the app, not only when the app starts afresh.
- **Delete the conversation asks once and goes away.** Tapping Delete twice could leave a question on screen that Back didn't close. The question now sits over everything, the page under it can't be tapped through it, and Back closes it.

**New**
- **Share on a contact's card:** Share with a QR code, or Share somewhere else (the contact as a card file). Call, Text, Email and Share sit under the name.
- **When a screenshot is blocked, the app says why,** with Keep screenshots blocked, Allow screenshot once, Turn screenshots on, and Do not show again.
- **A new dial pad:** bigger round keys, the number just above them, the people it matches above that, and Call at the bottom in reach of your thumb.
- **A contact's QR code carries the app's own logo** in the middle, and still scans.
- **Joining Plenty Connect says how far it's got:** "1,240 of 5,120 brought in".
- **Call details group the calls by day,** each with its direction, missed calls in red, the note and how long.
- **Big titles** at the top of Calls, Messages and Contacts, which shrink as you scroll; an empty tab shows its picture.
- **Quick replies scroll sideways** in a strip, so they never run off the screen at large text sizes.

**Changed**
- Deleting thousands at once (contacts, calls, conversations) uses Plenty Core's shared way of doing it: the message updates as it goes and ends with how many went.
- Back always goes back up the pages you came through, never round in a loop (Plenty Core's page stack). "It's been a while" and scheduled texts set their reminders through Plenty Core too.
- At large text sizes, a title or button never leaves one word alone on its last line.
- Rounder corners, fainter lines between rows, menus and dialogs all one width, and the roomier share menu.
- Built with Rust 1.101.0, pinned, so every build is the same. Built on Plenty Core 0.34.8.
