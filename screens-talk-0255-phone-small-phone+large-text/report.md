# Screens check: org.plentysoftware.phone.debug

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
- Settings › Voicemail: walked by no shard (the shards saw different Settings rows)
- Settings › Contact list: walked by no shard (the shards saw different Settings rows)
- Settings › Blocking and scams: walked by no shard (the shards saw different Settings rows)
- Settings › Accounts: walked by no shard (the shards saw different Settings rows)
- Settings › Notifications: walked by no shard (the shards saw different Settings rows)
- Settings › Make it yours: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Language and region: walked by no shard (the shards saw different Settings rows)
- Settings › Privacy and security: walked by no shard (the shards saw different Settings rows)
- Settings › Help: walked by no shard (the shards saw different Settings rows)
- Settings › About: walked by no shard (the shards saw different Settings rows)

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
  - (shard 2 of 5: walks Permissions, Format, Plenty Software of Settings' 21 rows)
- `009.png` small-phone+large-text: Settings › Permissions
  - Permissions: opened Permissions
  - Contacts, Not allowed: opened another app or Android's own screen
  - Phone, Not allowed: opened another app or Android's own screen
  - Notifications, Allowed: opened another app or Android's own screen
  - Nearby devices, Not allowed: opened another app or Android's own screen
  - App permissions: opened another app or Android's own screen
- `010.png` small-phone+large-text: Settings › Format
  - Format: opened Format
- `011.png` small-phone+large-text: Settings › Format › Date format, Use device default (30/12/2026) (a list of 9)
  - Date format, Use device default (30/12/2026): opened a list of 9 choices
- `012.png` small-phone+large-text: Settings › Format › Time format, Use device default (12-hour) (over the page)
  - Time format, Use device default (12-hour): opened a dialog
  - Plenty Software: opened another app or Android's own screen
  - Back from Permissions: Permissions › Settings › Calls, then out of the app
- adb's own failures, tried again: 0

# Coverage

21 top-level Settings rows, walked by 5 shards:

- Plenty Connect: shard none
- Other ways to sync: shard none
- Your data: shard none
- Backups: shard none
- Recycle bin: shard none
- Tabs: shard none
- Calls and dialpad: shard none
- Voicemail: shard none
- Contact list: shard none
- Blocking and scams: shard none
- Accounts: shard none
- Notifications: shard none
- Permissions: shard 2
- Make it yours: shard none
- Accessibility: shard none
- Language and region: shard none
- Format: shard 2
- Privacy and security: shard none
- Help: shard none
- About: shard none
- Plenty Software: shard 2

Every page walked (3): rows seen, walked, left on purpose:

- small-phone+large-text: Settings: 3 seen, 3 walked, 0 left
- small-phone+large-text: Settings › Permissions: 7 seen, 5 walked, 2 left
- small-phone+large-text: Settings › Format: 12 seen, 2 walked, 10 left
