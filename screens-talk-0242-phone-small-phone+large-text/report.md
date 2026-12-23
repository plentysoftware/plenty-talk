# Screens check: org.plentysoftware.phone.debug

## Problems

- shard 1 of 3 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 3 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Plenty Connect: walked by no shard (the shards saw different Settings rows)
- Settings › Your data: walked by no shard (the shards saw different Settings rows)
- Settings › Backups: walked by no shard (the shards saw different Settings rows)
- Settings › Tabs: walked by no shard (the shards saw different Settings rows)
- Settings › Calls and dialpad: walked by no shard (the shards saw different Settings rows)
- Settings › Contacts: walked by no shard (the shards saw different Settings rows)
- Settings › Blocking and scams: walked by no shard (the shards saw different Settings rows)
- Settings › Notifications: walked by no shard (the shards saw different Settings rows)
- Settings › Permissions: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Language and region: walked by no shard (the shards saw different Settings rows)
- Settings › Privacy and security: walked by no shard (the shards saw different Settings rows)
- Settings › Help: walked by no shard (the shards saw different Settings rows)
- Settings › Plenty Software: walked by no shard (the shards saw different Settings rows)

# Shard 2 of 3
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
  - (shard 2 of 3: walks Other ways to sync, Recycle bin, Voicemail, Accounts, Make it yours, Format, About of Settings' 21 rows)
- `009.png` small-phone+large-text: Settings › Other ways to sync
  - Other ways to sync: opened Other ways to sync
- `010.png` small-phone+large-text: Settings › Other ways to sync › Sync with another device, Off
  - Sync with another device, Off: opened Sync with another device
- `011.png` small-phone+large-text: Settings › Other ways to sync › Sync with another device, Off › Pair a device
  - Pair a device: opened Pair a device
- `012.png` small-phone+large-text: Settings › Other ways to sync › Sync through a folder, Off
  - Sync through a folder, Off: opened Sync through a folder
  - Choose folder, None: opened another app or Android's own screen
- `013.png` small-phone+large-text: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password (over the page)
  - Lock the sync files, With the backup password: opened a dialog
- `014.png` small-phone+large-text: Settings › Recycle bin
  - Recycle bin: opened Recycle bin
  - Use the recycle bin: already the chosen one: tapped again, nothing to change
- `015.png` small-phone+large-text: Settings › Voicemail
  - Voicemail: opened Voicemail
- `016.png` small-phone+large-text: Settings › Voicemail › Voicemail messages
  - Voicemail messages: opened Voicemail messages
- `017.png` small-phone+large-text: Settings › Accounts
  - Accounts: opened Accounts
- `018.png` small-phone+large-text: Settings › Accounts › This phone, 0 shown (over the page)
  - This phone, 0 shown: changed the page
- `019.png` small-phone+large-text: Settings › Accounts › This phone, Hidden (over the page)
  - This phone, Hidden: changed the page
- `020.png` small-phone+large-text: Settings › Accounts › New contacts go to, This phone (over the page)
  - New contacts go to, This phone: opened a dialog
- `021.png` small-phone+large-text: Settings › Make it yours
  - Make it yours: opened Make it yours
- `022.png` small-phone+large-text: Settings › Make it yours › Theme, True black (over the page)
  - Theme, True black: opened a dialog
- `023.png` small-phone+large-text: Settings › Make it yours › App colour (a list of 10)
  - App colour: opened a list of 10 choices
- `024.png` small-phone+large-text: Settings › Make it yours › Accent (a list of 10)
  - Accent: opened a list of 10 choices
- `025.png` small-phone+large-text: Settings › Make it yours › Same colours in every Plenty app (switched)
  - Same colours in every Plenty app: switched, then back
- `026.png` small-phone+large-text: Settings › Make it yours › Style, Plenty (over the page)
  - Style, Plenty: opened a dialog
- `027.png` small-phone+large-text: Settings › Make it yours › Corners, Round (over the page)
  - Corners, Round: opened a dialog
- `028.png` small-phone+large-text: Settings › Make it yours › Spacing, Normal (over the page)
  - Spacing, Normal: opened a dialog
- `029.png` small-phone+large-text: Settings › Make it yours › Names under the tabs, Always (over the page)
  - Names under the tabs, Always: opened a dialog
- `030.png` small-phone+large-text: Settings › Format
  - Format: opened Format
- `031.png` small-phone+large-text: Settings › Format › Date format, Region default: 23/12/2026 (a list of 9)
  - Date format, Region default: 23/12/2026: opened a list of 9 choices
- `032.png` small-phone+large-text: Settings › Format › Time format, Region default: 12-hour (over the page)
  - Time format, Region default: 12-hour: opened a dialog
- `033.png` small-phone+large-text: Settings › About
  - About: opened About
- `034.png` small-phone+large-text: Settings › About › App version, 0.24.2 (over the page)
  - App version, 0.24.2: changed the page
- `035.png` small-phone+large-text: Settings › About › Core version, 0.34.3 (over the page)
  - Core version, 0.34.3: changed the page
  - Made by, Plenty Software: opened another app or Android's own screen
  - What's new: opened another app or Android's own screen
  - Privacy: opened another app or Android's own screen

### small-phone+large-text: choices already chosen, tapped again (1)

- small-phone+large-text: Settings › Recycle bin › Use the recycle bin

# Coverage

21 top-level Settings rows, walked by 3 shards:

- Plenty Connect: shard none
- Other ways to sync: shard 2
- Your data: shard none
- Backups: shard none
- Recycle bin: shard 2
- Tabs: shard none
- Calls and dialpad: shard none
- Voicemail: shard 2
- Contacts: shard none
- Blocking and scams: shard none
- Accounts: shard 2
- Notifications: shard none
- Permissions: shard none
- Make it yours: shard 2
- Accessibility: shard none
- Language and region: shard none
- Format: shard 2
- Privacy and security: shard none
- Help: shard none
- About: shard 2
- Plenty Software: shard none

Every page walked (11): rows seen, walked, left on purpose:

- small-phone+large-text: Settings: 7 seen, 7 walked, 0 left
- small-phone+large-text: Settings › Other ways to sync: 3 seen, 2 walked, 1 left
- small-phone+large-text: Settings › Other ways to sync › Sync with another device, Off: 2 seen, 1 walked, 1 left
- small-phone+large-text: Settings › Other ways to sync › Sync through a folder, Off: 3 seen, 2 walked, 1 left
- small-phone+large-text: Settings › Recycle bin: 3 seen, 1 walked, 2 left
- small-phone+large-text: Settings › Voicemail: 3 seen, 1 walked, 2 left
- small-phone+large-text: Settings › Voicemail › Voicemail messages: 1 seen, 0 walked, 1 left
- small-phone+large-text: Settings › Accounts: 4 seen, 3 walked, 1 left
- small-phone+large-text: Settings › Make it yours: 19 seen, 8 walked, 11 left
- small-phone+large-text: Settings › Format: 12 seen, 2 walked, 10 left
- small-phone+large-text: Settings › About: 8 seen, 5 walked, 3 left
