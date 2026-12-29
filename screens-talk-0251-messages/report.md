# Screens check: org.plentysoftware.messages.debug

## Problems

- shard 2 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 4 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Plenty Connect: walked by no shard (the shards saw different Settings rows)
- Settings › Other ways to sync: walked by no shard (the shards saw different Settings rows)
- Settings › Your data: walked by no shard (the shards saw different Settings rows)
- Settings › Recycle bin: walked by no shard (the shards saw different Settings rows)
- Settings › Tabs: walked by no shard (the shards saw different Settings rows)
- Settings › Texts: walked by no shard (the shards saw different Settings rows)
- Settings › Contact list: walked by no shard (the shards saw different Settings rows)
- Settings › Blocking and scams: walked by no shard (the shards saw different Settings rows)
- Settings › Accounts: walked by no shard (the shards saw different Settings rows)
- Settings › Permissions: walked by no shard (the shards saw different Settings rows)
- Settings › Make it yours: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Language and region: walked by no shard (the shards saw different Settings rows)
- Settings › Format: walked by no shard (the shards saw different Settings rows)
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
  - (shard 1 of 4: walks Backups, Notifications of Settings' 20 rows)
- `009.png` normal: Settings › Backups
  - Backups: opened Backups
  - Backup folder, Not chosen: opened another app or Android's own screen
- `010.png` normal: Settings › Backups › How often, Off (over the page)
  - How often, Off: opened a dialog
- `011.png` normal: Settings › Backups › Keep, The newest 7 (a list of 9)
  - Keep, The newest 7: opened a list of 9 choices
- `012.png` normal: Settings › Backups › Password for backups (over the page)
  - Password for backups: opened a dialog
  - Back up now, Never: opened another app or Android's own screen
- `013.png` normal: Settings › Notifications
  - Notifications: opened Notifications
- `014.png` normal: Settings › Notifications › Sounds for people and groups
  - Sounds for people and groups: opened Sounds for people and groups
- `015.png` normal: Settings › Notifications › Muted conversations
  - Muted conversations: opened Muted conversations
  - Notification settings: opened another app or Android's own screen
  - Back from Sounds for people and groups: Sounds for people and groups › Notifications › Settings › Messages, then out of the app
- adb's own failures, tried again: 0

# Coverage

20 top-level Settings rows, walked by 4 shards:

- Plenty Connect: shard none
- Other ways to sync: shard none
- Your data: shard none
- Backups: shard 1
- Recycle bin: shard none
- Tabs: shard none
- Texts: shard none
- Contact list: shard none
- Blocking and scams: shard none
- Accounts: shard none
- Notifications: shard 1
- Permissions: shard none
- Make it yours: shard none
- Accessibility: shard none
- Language and region: shard none
- Format: shard none
- Privacy and security: shard none
- Help: shard none
- About: shard none
- Plenty Software: shard none

Every page walked (5): rows seen, walked, left on purpose:

- normal: Settings: 4 seen, 2 walked, 2 left
- normal: Settings › Backups: 15 seen, 5 walked, 10 left
- normal: Settings › Notifications: 4 seen, 3 walked, 1 left
- normal: Settings › Notifications › Sounds for people and groups: 1 seen, 0 walked, 1 left
- normal: Settings › Notifications › Muted conversations: 1 seen, 0 walked, 1 left
