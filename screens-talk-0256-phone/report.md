# Screens check: org.plentysoftware.phone.debug

## Problems

- shard 2 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 4 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Other ways to sync: walked by no shard (the shards saw different Settings rows)
- Settings › Your data: walked by no shard (the shards saw different Settings rows)
- Settings › Backups: walked by no shard (the shards saw different Settings rows)
- Settings › Tabs: walked by no shard (the shards saw different Settings rows)
- Settings › Calls and dialpad: walked by no shard (the shards saw different Settings rows)
- Settings › Voicemail: walked by no shard (the shards saw different Settings rows)
- Settings › Contact list: walked by no shard (the shards saw different Settings rows)
- Settings › Blocking and scams: walked by no shard (the shards saw different Settings rows)
- Settings › Accounts: walked by no shard (the shards saw different Settings rows)
- Settings › Send my settings: walked by no shard (the shards saw different Settings rows)
- Settings › Use settings from a file: walked by no shard (the shards saw different Settings rows)
- Settings › Notifications: walked by no shard (the shards saw different Settings rows)
- Settings › Permissions: walked by no shard (the shards saw different Settings rows)
- Settings › Make it yours: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Language and region: walked by no shard (the shards saw different Settings rows)
- Settings › Privacy and security: walked by no shard (the shards saw different Settings rows)
- Settings › Help: walked by no shard (the shards saw different Settings rows)
- Settings › About: walked by no shard (the shards saw different Settings rows)
- Settings › Plenty Software: walked by no shard (the shards saw different Settings rows)

# Shard 1 of 4
## normal

- `001.png` normal: first open 1
- `002.png` normal: first open 2
- `003.png` normal: first open 3
- `004.png` normal: Join Plenty Connect
- `005.png` normal: Join Plenty Connect › why the camera
  - (Android asked for the camera: Don't allow)
- `006.png` normal: Join Plenty Connect, the camera refused or none
  - Join Plenty Connect: Scan and Paste together; backed out to Plenty Connect
- `007.png` normal: main screen
- `008.png` normal: Settings
  - (shard 1 of 4: walks Plenty Connect, Recycle bin, Format of Settings' 23 rows)
- `009.png` normal: Settings › Plenty Connect
  - Plenty Connect: opened Plenty Connect
- `010.png` normal: Settings › Plenty Connect › Join Plenty Connect
  - Join Plenty Connect: opened Join Plenty Connect (walked on its own above), then back
- `011.png` normal: Settings › Recycle bin
  - Recycle bin: opened Recycle bin
- `012.png` normal: Settings › Recycle bin › More options (over the page)
  - More options: opened a dialog
  - Use the recycle bin: already the chosen one: tapped again, nothing to change
- `013.png` normal: Settings › Format
  - Format: opened Format
- `014.png` normal: Settings › Format › Date format, Use device default (31/12/2026) (a list of 9)
  - Date format, Use device default (31/12/2026): opened a list of 9 choices
- `015.png` normal: Settings › Format › Time format, Use device default (12-hour) (over the page)
  - Time format, Use device default (12-hour): opened a dialog
  - Back from Plenty Connect: Plenty Connect › Settings › Calls, then out of the app

### normal: choices already chosen, tapped again (1)

- normal: Settings › Recycle bin › Use the recycle bin
- adb's own failures, tried again: 0

# Coverage

23 top-level Settings rows, walked by 4 shards:

- Plenty Connect: shard 1
- Other ways to sync: shard none
- Your data: shard none
- Backups: shard none
- Recycle bin: shard 1
- Tabs: shard none
- Calls and dialpad: shard none
- Voicemail: shard none
- Contact list: shard none
- Blocking and scams: shard none
- Accounts: shard none
- Send my settings: shard none
- Use settings from a file: shard none
- Notifications: shard none
- Permissions: shard none
- Make it yours: shard none
- Accessibility: shard none
- Language and region: shard none
- Format: shard 1
- Privacy and security: shard none
- Help: shard none
- About: shard none
- Plenty Software: shard none

Every page walked (4): rows seen, walked, left on purpose:

- normal: Settings: 5 seen, 3 walked, 2 left
- normal: Settings › Plenty Connect: 2 seen, 1 walked, 1 left
- normal: Settings › Recycle bin: 4 seen, 2 walked, 2 left
- normal: Settings › Format: 12 seen, 2 walked, 10 left
