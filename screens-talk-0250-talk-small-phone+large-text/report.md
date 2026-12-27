# Screens check: org.plentysoftware.talk.debug

## Problems

- shard 1 of 5 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 5 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 4 of 5 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 5 of 5 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Plenty Connect: walked by no shard (the shards saw different Settings rows)
- Settings › Other ways to sync: walked by no shard (the shards saw different Settings rows)
- Settings › Your data: walked by no shard (the shards saw different Settings rows)
- Settings › Backups: walked by no shard (the shards saw different Settings rows)
- Settings › Recycle bin: walked by no shard (the shards saw different Settings rows)
- Settings › Tabs: walked by no shard (the shards saw different Settings rows)
- Settings › Calls and dialpad: walked by no shard (the shards saw different Settings rows)
- Settings › Texts: walked by no shard (the shards saw different Settings rows)
- Settings › Contact list: walked by no shard (the shards saw different Settings rows)
- Settings › Blocking and scams: walked by no shard (the shards saw different Settings rows)
- Settings › Accounts: walked by no shard (the shards saw different Settings rows)
- Settings › Notifications: walked by no shard (the shards saw different Settings rows)
- Settings › Permissions: walked by no shard (the shards saw different Settings rows)
- Settings › Make it yours: walked by no shard (the shards saw different Settings rows)
- Settings › Format: walked by no shard (the shards saw different Settings rows)
- Settings › Privacy and security: walked by no shard (the shards saw different Settings rows)
- Settings › Help: walked by no shard (the shards saw different Settings rows)
- Settings › Plenty Software: walked by no shard (the shards saw different Settings rows)

# Shard 2 of 5
## small-phone+large-text

- `001.png` small-phone+large-text: first open 1
- `002.png` small-phone+large-text: first open 2
- `003.png` small-phone+large-text: first open 3
- `004.png` small-phone+large-text: Join Plenty Connect
- `005.png` small-phone+large-text: Join Plenty Connect › why the camera
  - (Android asked for the camera: Don't allow)
- `006.png` small-phone+large-text: Join Plenty Connect, the camera refused or none
  - Join Plenty Connect: Scan and Paste together; backed out to Plenty Connect
- `007.png` small-phone+large-text: main screen
- `008.png` small-phone+large-text: Settings
  - (shard 2 of 5: walks Voicemail, Accessibility, Language and region, About of Settings' 22 rows)
- `009.png` small-phone+large-text: Settings › Voicemail
  - Voicemail: opened Voicemail
- `010.png` small-phone+large-text: Settings › Voicemail › Voicemail messages
  - Voicemail messages: opened Voicemail messages
- `011.png` small-phone+large-text: Settings › Accessibility
  - Accessibility: opened Accessibility
- `012.png` small-phone+large-text: Settings › Accessibility › Text size, Normal (over the page)
  - Text size, Normal: opened a dialog
- `013.png` small-phone+large-text: Settings › Accessibility › Bold text. Heavier letters everywhere, easier to read. (switched)
  - Bold text. Heavier letters everywhere, easier to read.: switched, then back
- `014.png` small-phone+large-text: Settings › Accessibility › Bold text (switched)
  - Bold text: switched, then back
- `015.png` small-phone+large-text: Settings › Accessibility › High contrast (switched)
  - High contrast: switched, then back
- `016.png` small-phone+large-text: Settings › Accessibility › Easier reading spacing. More space between letters and lines. Can help with dyslexia. (switched)
  - Easier reading spacing. More space between letters and lines. Can help with dyslexia.: switched, then back
- `017.png` small-phone+large-text: Settings › Accessibility › Easier reading spacing (switched)
  - Easier reading spacing: switched, then back
- `018.png` small-phone+large-text: Settings › Accessibility › Show ticks on switches (switched)
  - Show ticks on switches: switched, then back
- `019.png` small-phone+large-text: Settings › Accessibility › Bigger buttons. Every button, tab and row at least finger-sized. (switched)
  - Bigger buttons. Every button, tab and row at least finger-sized.: switched, then back
- `020.png` small-phone+large-text: Settings › Accessibility › Bigger buttons (switched)
  - Bigger buttons: switched, then back
- `021.png` small-phone+large-text: Settings › Accessibility › No swiping. Nothing happens by swiping; use the buttons instead. (switched)
  - No swiping. Nothing happens by swiping; use the buttons instead.: switched, then back
- `022.png` small-phone+large-text: Settings › Accessibility › No swiping (switched)
  - No swiping: switched, then back
- `023.png` small-phone+large-text: Settings › Accessibility › Less motion (switched)
  - Less motion: switched, then back
- `024.png` small-phone+large-text: Settings › Accessibility › Messages stay longer. Short messages at the bottom of the screen stay longer. (switched)
  - Messages stay longer. Short messages at the bottom of the screen stay longer.: switched, then back
- `025.png` small-phone+large-text: Settings › Accessibility › Messages stay longer (switched)
  - Messages stay longer: switched, then back
  - Phone's accessibility settings: opened another app or Android's own screen
- `026.png` small-phone+large-text: Settings › Language and region
  - Language and region: opened Language and region
- `027.png` small-phone+large-text: Settings › Language and region › Language, English (over the page)
  - Language, English: opened a dialog
- `028.png` small-phone+large-text: Settings › Language and region › Region, As the phone: Australia (a list of 9)
  - Region, As the phone: Australia: opened a list of 9 choices
- `029.png` small-phone+large-text: Settings › About
  - About: opened About
- `030.png` small-phone+large-text: Settings › About › App version, 0.25.0 (over the page)
  - App version, 0.25.0: changed the page
- `031.png` small-phone+large-text: Settings › About › Core version, 0.34.9 (over the page)
  - Core version, 0.34.9: changed the page
  - Made by, Plenty Software: opened another app or Android's own screen
  - What's new: opened another app or Android's own screen
  - Privacy: opened another app or Android's own screen
  - Back from Voicemail messages: Voicemail messages › Voicemail › Settings › Calls, then out of the app

# Coverage

22 top-level Settings rows, walked by 5 shards:

- Plenty Connect: shard none
- Other ways to sync: shard none
- Your data: shard none
- Backups: shard none
- Recycle bin: shard none
- Tabs: shard none
- Calls and dialpad: shard none
- Voicemail: shard 2
- Texts: shard none
- Contact list: shard none
- Blocking and scams: shard none
- Accounts: shard none
- Notifications: shard none
- Permissions: shard none
- Make it yours: shard none
- Accessibility: shard 2
- Language and region: shard 2
- Format: shard none
- Privacy and security: shard none
- Help: shard none
- About: shard 2
- Plenty Software: shard none

Every page walked (6): rows seen, walked, left on purpose:

- small-phone+large-text: Settings: 4 seen, 4 walked, 0 left
- small-phone+large-text: Settings › Voicemail: 3 seen, 1 walked, 2 left
- small-phone+large-text: Settings › Voicemail › Voicemail messages: 1 seen, 0 walked, 1 left
- small-phone+large-text: Settings › Accessibility: 16 seen, 15 walked, 1 left
- small-phone+large-text: Settings › Language and region: 12 seen, 2 walked, 10 left
- small-phone+large-text: Settings › About: 8 seen, 5 walked, 3 left
