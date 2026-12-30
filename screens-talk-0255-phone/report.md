# Screens check: org.plentysoftware.phone.debug

## Problems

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
- Settings › Help: walked by no shard (the shards saw different Settings rows)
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
  - (shard 1 of 4: walks Privacy and security, About of Settings' 21 rows)
- `009.png` normal: Settings › Privacy and security
  - Privacy and security: opened Privacy and security
- `010.png` normal: Settings › Privacy and security › App lock, Off (a list of 16)
  - App lock, Off: opened a list of 16 choices
- `011.png` normal: Settings › Privacy and security › Hide from screenshots (switched)
  - Hide from screenshots: switched, then back
- `012.png` normal: Settings › Privacy and security › Lock the data on this phone. Off: this phone isn't joined (switched)
  - Lock the data on this phone. Off: this phone isn't joined: switched, then back
- `013.png` normal: Settings › Privacy and security › Lock the data on this phone. On (over the page)
  - Lock the data on this phone. On: opened a dialog
- `014.png` normal: Settings › Privacy and security › Lock the data on this phone (over the page)
  - Lock the data on this phone: opened a dialog
- `015.png` normal: Settings › About
  - About: opened About
- `016.png` normal: Settings › About › App version, 0.25.4 (over the page)
  - App version, 0.25.4: changed the page
- `017.png` normal: Settings › About › Core version, 0.35.1 (over the page)
  - Core version, 0.35.1: changed the page
  - Made by, Plenty Software: opened another app or Android's own screen
- `018.png` normal: Settings › About › What's new (over the page)
  - What's new: changed the page
  - (came back to About, not Settings)
  - (Back brought the walk to Settings again: carrying on)
  - Back from Privacy and security: Privacy and security › Settings › Calls, then out of the app
- adb's own failures, tried again: 0

# Shard 2 of 4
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
  - (shard 2 of 4: walks Backups, Voicemail, Accounts, Notifications, Make it yours of Settings' 21 rows)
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
- `013.png` normal: Settings › Voicemail
  - Voicemail: opened Voicemail
- `014.png` normal: Settings › Voicemail › Voicemail messages
  - Voicemail messages: opened Voicemail messages
- `015.png` normal: Settings › Accounts
  - Accounts: opened Accounts
- `016.png` normal: Settings › Accounts › This phone, 0 shown (over the page)
  - This phone, 0 shown: changed the page
- `017.png` normal: Settings › Accounts › This phone, Hidden (over the page)
  - This phone, Hidden: changed the page
- `018.png` normal: Settings › Accounts › New contacts go to, This phone (over the page)
  - New contacts go to, This phone: opened a dialog
- `019.png` normal: Settings › Notifications
  - Notifications: opened Notifications
  - Notification settings: opened another app or Android's own screen
- `020.png` normal: Settings › Make it yours
  - Make it yours: opened Make it yours
- `021.png` normal: Settings › Make it yours › Theme, True black (over the page)
  - Theme, True black: opened a dialog
- `022.png` normal: Settings › Make it yours › App colour (a list of 10)
  - App colour: opened a list of 10 choices
- `023.png` normal: Settings › Make it yours › Accent (a list of 10)
  - Accent: opened a list of 10 choices
- `024.png` normal: Settings › Make it yours › Same colours in every Plenty app (switched)
  - Same colours in every Plenty app: switched, then back
- `025.png` normal: Settings › Make it yours › Style, Plenty (over the page)
  - Style, Plenty: opened a dialog
- `026.png` normal: Settings › Make it yours › Corners, Round (over the page)
  - Corners, Round: opened a dialog
- `027.png` normal: Settings › Make it yours › Spacing, Normal (over the page)
  - Spacing, Normal: opened a dialog
- `028.png` normal: Settings › Make it yours › Names under the tabs, Always (over the page)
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
- Privacy and security: shard 1
- Help: shard none
- About: shard 1
- Plenty Software: shard none

Every page walked (9): rows seen, walked, left on purpose:

- normal: Settings: 9 seen, 7 walked, 2 left
- normal: Settings › Privacy and security: 22 seen, 5 walked, 17 left
- normal: Settings › About: 7 seen, 4 walked, 3 left
- normal: Settings › Backups: 15 seen, 5 walked, 10 left
- normal: Settings › Voicemail: 3 seen, 1 walked, 2 left
- normal: Settings › Voicemail › Voicemail messages: 1 seen, 0 walked, 1 left
- normal: Settings › Accounts: 4 seen, 3 walked, 1 left
- normal: Settings › Notifications: 2 seen, 1 walked, 1 left
- normal: Settings › Make it yours: 19 seen, 8 walked, 11 left
