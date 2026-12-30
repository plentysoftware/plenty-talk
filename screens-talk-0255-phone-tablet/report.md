# Screens check: org.plentysoftware.phone.debug

## Problems

- shard 1 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 4 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Plenty Connect: walked by no shard (the shards saw different Settings rows)
- Settings › Other ways to sync: walked by no shard (the shards saw different Settings rows)
- Settings › Your data: walked by no shard (the shards saw different Settings rows)
- Settings › Recycle bin: walked by no shard (the shards saw different Settings rows)
- Settings › Tabs: walked by no shard (the shards saw different Settings rows)
- Settings › Calls and dialpad: walked by no shard (the shards saw different Settings rows)
- Settings › Contact list: walked by no shard (the shards saw different Settings rows)
- Settings › Blocking and scams: walked by no shard (the shards saw different Settings rows)
- Settings › Permissions: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Language and region: walked by no shard (the shards saw different Settings rows)
- Settings › Format: walked by no shard (the shards saw different Settings rows)
- Settings › Privacy and security: walked by no shard (the shards saw different Settings rows)
- Settings › Help: walked by no shard (the shards saw different Settings rows)
- Settings › About: walked by no shard (the shards saw different Settings rows)
- Settings › Plenty Software: walked by no shard (the shards saw different Settings rows)

# Shard 2 of 4
## tablet

- `001.png` tablet: first open 1
- `002.png` tablet: first open 2
- `003.png` tablet: first open 3
- `004.png` tablet: Join Plenty Connect
- `005.png` tablet: Join Plenty Connect › why the camera
  - (Android asked for the camera: Don't allow)
- `006.png` tablet: Join Plenty Connect, the camera refused or none
  - Join Plenty Connect: Scan and Paste together; backed out to Plenty Connect
- `007.png` tablet: main screen
- `008.png` tablet: Settings
  - (shard 2 of 4: walks Backups, Voicemail, Accounts, Notifications, Make it yours of Settings' 21 rows)
- `009.png` tablet: Settings › Backups
  - Backups: opened Backups
  - Backup folder, Not chosen: opened another app or Android's own screen
- `010.png` tablet: Settings › Backups › How often, Off (over the page)
  - How often, Off: opened a dialog
- `011.png` tablet: Settings › Backups › Keep, The newest 7 (a list of 9)
  - Keep, The newest 7: opened a list of 9 choices
- `012.png` tablet: Settings › Backups › Password for backups (over the page)
  - Password for backups: opened a dialog
  - Back up now, Never: opened another app or Android's own screen
- `013.png` tablet: Settings › Voicemail
  - Voicemail: opened Voicemail
- `014.png` tablet: Settings › Voicemail › Voicemail messages
  - Voicemail messages: opened Voicemail messages
- `015.png` tablet: Settings › Accounts
  - Accounts: opened Accounts
- `016.png` tablet: Settings › Accounts › This phone, 0 shown (over the page)
  - This phone, 0 shown: changed the page
- `017.png` tablet: Settings › Accounts › This phone, Hidden (over the page)
  - This phone, Hidden: changed the page
- `018.png` tablet: Settings › Accounts › New contacts go to, This phone (over the page)
  - New contacts go to, This phone: opened a dialog
- `019.png` tablet: Settings › Notifications
  - Notifications: opened Notifications
  - Notification settings: opened another app or Android's own screen
- `020.png` tablet: Settings › Make it yours
  - Make it yours: opened Make it yours
- `021.png` tablet: Settings › Make it yours › Theme, True black (over the page)
  - Theme, True black: opened a dialog
- `022.png` tablet: Settings › Make it yours › App colour (a list of 10)
  - App colour: opened a list of 10 choices
- `023.png` tablet: Settings › Make it yours › Accent (a list of 10)
  - Accent: opened a list of 10 choices
- `024.png` tablet: Settings › Make it yours › Same colours in every Plenty app (switched)
  - Same colours in every Plenty app: switched, then back
- `025.png` tablet: Settings › Make it yours › Style, Plenty (over the page)
  - Style, Plenty: opened a dialog
- `026.png` tablet: Settings › Make it yours › Corners, Round (over the page)
  - Corners, Round: opened a dialog
- `027.png` tablet: Settings › Make it yours › Spacing, Normal (over the page)
  - Spacing, Normal: opened a dialog
- `028.png` tablet: Settings › Make it yours › Names under the tabs, Always (over the page)
  - Names under the tabs, Always: opened a dialog
  - Back from Voicemail messages: Voicemail messages › Voicemail › Settings › Calls, then out of the app
- adb's own failures, tried again: 0

# Coverage

21 top-level Settings rows, walked by 4 shards:

- Plenty Connect: shard none
- Other ways to sync: shard none
- Your data: shard none
- Backups: shard 2
- Recycle bin: shard none
- Tabs: shard none
- Calls and dialpad: shard none
- Voicemail: shard 2
- Contact list: shard none
- Blocking and scams: shard none
- Accounts: shard 2
- Notifications: shard 2
- Permissions: shard none
- Make it yours: shard 2
- Accessibility: shard none
- Language and region: shard none
- Format: shard none
- Privacy and security: shard none
- Help: shard none
- About: shard none
- Plenty Software: shard none

Every page walked (7): rows seen, walked, left on purpose:

- tablet: Settings: 5 seen, 5 walked, 0 left
- tablet: Settings › Backups: 15 seen, 5 walked, 10 left
- tablet: Settings › Voicemail: 3 seen, 1 walked, 2 left
- tablet: Settings › Voicemail › Voicemail messages: 1 seen, 0 walked, 1 left
- tablet: Settings › Accounts: 4 seen, 3 walked, 1 left
- tablet: Settings › Notifications: 2 seen, 1 walked, 1 left
- tablet: Settings › Make it yours: 19 seen, 8 walked, 11 left
