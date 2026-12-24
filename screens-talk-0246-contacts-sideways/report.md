# Screens check: org.plentysoftware.contacts.debug

## Problems

- shard 2 of 2 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Other ways to sync: walked by no shard (the shards saw different Settings rows)
- Settings › Backups: walked by no shard (the shards saw different Settings rows)
- Settings › Contacts: walked by no shard (the shards saw different Settings rows)
- Settings › Accounts: walked by no shard (the shards saw different Settings rows)
- Settings › Permissions: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Format: walked by no shard (the shards saw different Settings rows)
- Settings › Help: walked by no shard (the shards saw different Settings rows)
- Settings › Plenty Software: walked by no shard (the shards saw different Settings rows)

# Shard 1 of 2
## sideways

- `001.png` sideways: first open 1
- `002.png` sideways: first open 2
- `003.png` sideways: Join Plenty Connect
- `004.png` sideways: Join Plenty Connect › why the camera
  - (Android asked for the camera: Don't allow)
- `005.png` sideways: Join Plenty Connect, the camera refused or none
  - Join Plenty Connect: Scan and Paste together; backed out to Plenty Connect
- `006.png` sideways: main screen
- `007.png` sideways: Settings
  - (shard 1 of 2: walks Plenty Connect, Your data, Recycle bin, Blocking and scams, Notifications, Make it yours, Language and region, Privacy and security, About of Settings' 18 rows)
- `008.png` sideways: Settings › Plenty Connect
  - Plenty Connect: opened Plenty Connect
- `009.png` sideways: Settings › Plenty Connect › Join Plenty Connect
  - Join Plenty Connect: opened Join Plenty Connect (walked on its own above), then back
- `010.png` sideways: Settings › Your data
  - Your data: opened Your data
- `011.png` sideways: Settings › Your data › Choose what to export (over the page)
  - Choose what to export: changed the page
  - Choose what to import: opened another app or Android's own screen
- `012.png` sideways: Settings › Your data › Transfer between devices
  - Transfer between devices: opened Move your data
  - Save to a folder: opened another app or Android's own screen
  - Share: opened another app or Android's own screen
- `013.png` sideways: Settings › Your data › Transfer between devices › Send to a device nearby (over the page)
  - Send to a device nearby: opened a dialog
  - From a file: opened another app or Android's own screen
- `014.png` sideways: Settings › Your data › What's stored (over the page)
  - What's stored: opened a dialog
- `015.png` sideways: Settings › Recycle bin
  - Recycle bin: opened Recycle bin
  - Use the recycle bin: already the chosen one: tapped again, nothing to change
- `016.png` sideways: Settings › Blocking and scams
  - Blocking and scams: opened Blocking and scams
- `017.png` sideways: Settings › Blocking and scams › Blocked numbers
  - Blocked numbers: opened Blocked numbers
  - Import blocked numbers: opened another app or Android's own screen
- `018.png` sideways: Settings › Blocking and scams › Block numbers not in contacts (switched)
  - Block numbers not in contacts: switched, then back
- `019.png` sideways: Settings › Blocking and scams › Block hidden numbers (switched)
  - Block hidden numbers: switched, then back
- `020.png` sideways: Settings › Notifications
  - Notifications: opened Notifications
  - Notification settings: opened another app or Android's own screen
- `021.png` sideways: Settings › Make it yours
  - Make it yours: opened Make it yours
- `022.png` sideways: Settings › Make it yours › Theme, True black (over the page)
  - Theme, True black: opened a dialog
- `023.png` sideways: Settings › Make it yours › App colour (a list of 10)
  - App colour: opened a list of 10 choices
- `024.png` sideways: Settings › Make it yours › Accent (a list of 10)
  - Accent: opened a list of 10 choices
- `025.png` sideways: Settings › Make it yours › Same colours in every Plenty app (switched)
  - Same colours in every Plenty app: switched, then back
- `026.png` sideways: Settings › Make it yours › Style, Plenty (over the page)
  - Style, Plenty: opened a dialog
- `027.png` sideways: Settings › Make it yours › Corners, Round (over the page)
  - Corners, Round: opened a dialog
- `028.png` sideways: Settings › Make it yours › Spacing, Normal (over the page)
  - Spacing, Normal: opened a dialog
- `029.png` sideways: Settings › Language and region
  - Language and region: opened Language and region
- `030.png` sideways: Settings › Language and region › Language, English (over the page)
  - Language, English: opened a dialog
- `031.png` sideways: Settings › Language and region › Region, As the phone: Australia (over the page)
  - Region, As the phone: Australia: opened a dialog
- `032.png` sideways: Settings › Privacy and security
  - Privacy and security: opened Privacy and security
- `033.png` sideways: Settings › Privacy and security › App lock, Off (a list of 12)
  - App lock, Off: opened a list of 12 choices
- `034.png` sideways: Settings › Privacy and security › Hide from screenshots (switched)
  - Hide from screenshots: switched, then back
- `035.png` sideways: Settings › About
  - About: opened About
- `036.png` sideways: Settings › About › App version, 0.24.6 (over the page)
  - App version, 0.24.6: changed the page
- `037.png` sideways: Settings › About › Core version, 0.34.6 (over the page)
  - Core version, 0.34.6: changed the page
  - Made by, Plenty Software: opened another app or Android's own screen
  - What's new: opened another app or Android's own screen
  - Privacy: opened another app or Android's own screen

### sideways: choices already chosen, tapped again (1)

- sideways: Settings › Recycle bin › Use the recycle bin

# Coverage

18 top-level Settings rows, walked by 2 shards:

- Plenty Connect: shard 1
- Other ways to sync: shard none
- Your data: shard 1
- Backups: shard none
- Recycle bin: shard 1
- Contacts: shard none
- Blocking and scams: shard 1
- Accounts: shard none
- Notifications: shard 1
- Permissions: shard none
- Make it yours: shard 1
- Accessibility: shard none
- Language and region: shard 1
- Format: shard none
- Privacy and security: shard 1
- Help: shard none
- About: shard 1
- Plenty Software: shard none

Every page walked (12): rows seen, walked, left on purpose:

- sideways: Settings: 11 seen, 9 walked, 2 left
- sideways: Settings › Plenty Connect: 2 seen, 1 walked, 1 left
- sideways: Settings › Your data: 6 seen, 4 walked, 2 left
- sideways: Settings › Your data › Transfer between devices: 6 seen, 4 walked, 2 left
- sideways: Settings › Recycle bin: 3 seen, 1 walked, 2 left
- sideways: Settings › Blocking and scams: 5 seen, 4 walked, 1 left
- sideways: Settings › Blocking and scams › Blocked numbers: 1 seen, 0 walked, 1 left
- sideways: Settings › Notifications: 2 seen, 1 walked, 1 left
- sideways: Settings › Make it yours: 18 seen, 7 walked, 11 left
- sideways: Settings › Language and region: 3 seen, 2 walked, 1 left
- sideways: Settings › Privacy and security: 15 seen, 2 walked, 13 left
- sideways: Settings › About: 8 seen, 5 walked, 3 left
