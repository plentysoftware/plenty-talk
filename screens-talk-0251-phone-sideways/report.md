# Screens check: org.plentysoftware.phone.debug

## Problems

- shard 1 of 5 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 5 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 4 of 5 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Other ways to sync: walked by no shard (the shards saw different Settings rows)
- Settings › Your data: walked by no shard (the shards saw different Settings rows)
- Settings › Recycle bin: walked by no shard (the shards saw different Settings rows)
- Settings › Calls and dialpad: walked by no shard (the shards saw different Settings rows)
- Settings › Voicemail: walked by no shard (the shards saw different Settings rows)
- Settings › Contact list: walked by no shard (the shards saw different Settings rows)
- Settings › Accounts: walked by no shard (the shards saw different Settings rows)
- Settings › Notifications: walked by no shard (the shards saw different Settings rows)
- Settings › Make it yours: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Language and region: walked by no shard (the shards saw different Settings rows)
- Settings › Privacy and security: walked by no shard (the shards saw different Settings rows)
- Settings › Help: walked by no shard (the shards saw different Settings rows)
- Settings › About: walked by no shard (the shards saw different Settings rows)

# Shard 2 of 5
## sideways

- `001.png` sideways: first open 1
- `002.png` sideways: first open 2
- `003.png` sideways: first open 3
- `004.png` sideways: Join Plenty Connect
- `005.png` sideways: Join Plenty Connect › why the camera
  - (Android asked for the camera: Don't allow)
- `006.png` sideways: Join Plenty Connect, the camera refused or none
  - Join Plenty Connect: Scan and Paste together; backed out to Plenty Connect
- `007.png` sideways: main screen
- `008.png` sideways: Settings
  - (shard 2 of 5: walks Permissions, Format, Plenty Software of Settings' 21 rows)
- `009.png` sideways: Settings › Permissions
  - Permissions: opened Permissions
  - Contacts, Not allowed: opened another app or Android's own screen
  - Phone, Not allowed: opened another app or Android's own screen
  - Notifications, Allowed: opened another app or Android's own screen
  - Nearby devices, Not allowed: opened another app or Android's own screen
  - App permissions: opened another app or Android's own screen
- `010.png` sideways: Settings › Format
  - Format: opened Format
- `011.png` sideways: Settings › Format › Date format, Use device default (29/12/2026) (over the page)
  - Date format, Use device default (29/12/2026): opened a dialog
- `012.png` sideways: Settings › Format › Time format, Use device default (12-hour) (over the page)
  - Time format, Use device default (12-hour): opened a dialog
  - Plenty Software: opened another app or Android's own screen
  - Back from Permissions: Permissions › Settings › Choose a call to see its details here., then out of the app
- adb's own failures, tried again: 0

# Shard 5 of 5
## sideways

- `001.png` sideways: first open 1
- `002.png` sideways: first open 2
- `003.png` sideways: first open 3
- `004.png` sideways: Join Plenty Connect
- `005.png` sideways: Join Plenty Connect › why the camera
  - (Android asked for the camera: Don't allow)
- `006.png` sideways: Join Plenty Connect, the camera refused or none
  - Join Plenty Connect: Scan and Paste together; backed out to Plenty Connect
- `007.png` sideways: main screen
- `008.png` sideways: Settings
  - (shard 5 of 5: walks Plenty Connect, Backups, Tabs, Blocking and scams of Settings' 21 rows)
- `009.png` sideways: Settings › Plenty Connect
  - Plenty Connect: opened Plenty Connect
- `010.png` sideways: Settings › Plenty Connect › Join Plenty Connect
  - Join Plenty Connect: opened Join Plenty Connect (walked on its own above), then back
- `011.png` sideways: Settings › Backups
  - Backups: opened Backups
  - Backup folder, Not chosen: opened another app or Android's own screen
- `012.png` sideways: Settings › Backups › How often, Off (over the page)
  - How often, Off: opened a dialog
- `013.png` sideways: Settings › Backups › Keep, The newest 7 (over the page)
  - Keep, The newest 7: opened a dialog
- `014.png` sideways: Settings › Backups › Password for backups (over the page)
  - Password for backups: opened a dialog
  - Back up now, Never: opened another app or Android's own screen
- `015.png` sideways: Settings › Tabs
  - Tabs: opened Tabs
- `016.png` sideways: Settings › Tabs › Show the Calls tab (switched)
  - Show the Calls tab: switched, then back
- `017.png` sideways: Settings › Tabs › Show the Contacts tab (switched)
  - Show the Contacts tab: switched, then back
- `018.png` sideways: Settings › Tabs › Open on, The tab used last (over the page)
  - Open on, The tab used last: opened a dialog
- `019.png` sideways: Settings › Blocking and scams
  - Blocking and scams: opened Blocking and scams
- `020.png` sideways: Settings › Blocking and scams › Blocked numbers
  - Blocked numbers: opened Blocked numbers
  - Import blocked numbers: opened another app or Android's own screen
- `021.png` sideways: Settings › Blocking and scams › Block numbers not in contacts (switched)
  - Block numbers not in contacts: switched, then back
- `022.png` sideways: Settings › Blocking and scams › Block hidden numbers (switched)
  - Block hidden numbers: switched, then back
- `023.png` sideways: Settings › Blocking and scams › Silence unknown callers (switched)
  - Silence unknown callers: switched, then back
- `024.png` sideways: Settings › Blocking and scams › Check calls and texts for scams (switched)
  - Check calls and texts for scams: switched, then back
- `025.png` sideways: Settings › Blocking and scams › Send scam numbers to voicemail (switched)
  - Send scam numbers to voicemail: switched, then back
  - Back from Blocked numbers: Blocked numbers › Blocking and scams › Settings › Choose a call to see its details here., then out of the app
- adb's own failures, tried again: 0

# Coverage

21 top-level Settings rows, walked by 5 shards:

- Plenty Connect: shard 5
- Other ways to sync: shard none
- Your data: shard none
- Backups: shard 5
- Recycle bin: shard none
- Tabs: shard 5
- Calls and dialpad: shard none
- Voicemail: shard none
- Contact list: shard none
- Blocking and scams: shard 5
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

Every page walked (8): rows seen, walked, left on purpose:

- sideways: Settings: 7 seen, 7 walked, 0 left
- sideways: Settings › Permissions: 7 seen, 5 walked, 2 left
- sideways: Settings › Format: 3 seen, 2 walked, 1 left
- sideways: Settings › Plenty Connect: 2 seen, 1 walked, 1 left
- sideways: Settings › Backups: 6 seen, 5 walked, 1 left
- sideways: Settings › Tabs: 4 seen, 3 walked, 1 left
- sideways: Settings › Blocking and scams: 8 seen, 7 walked, 1 left
- sideways: Settings › Blocking and scams › Blocked numbers: 1 seen, 0 walked, 1 left
