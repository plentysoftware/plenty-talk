# Screens check: org.plentysoftware.talk.debug

## Problems

- shard 1 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 4 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Plenty Connect: walked by no shard (the shards saw different Settings rows)
- Settings › Other ways to sync: walked by no shard (the shards saw different Settings rows)
- Settings › Your data: walked by no shard (the shards saw different Settings rows)
- Settings › Backups: walked by no shard (the shards saw different Settings rows)
- Settings › Recycle bin: walked by no shard (the shards saw different Settings rows)
- Settings › Tabs: walked by no shard (the shards saw different Settings rows)
- Settings › Calls and dialpad: walked by no shard (the shards saw different Settings rows)
- Settings › Texts: walked by no shard (the shards saw different Settings rows)
- Settings › Contact list: walked by no shard (the shards saw different Settings rows)
- Settings › Accounts: walked by no shard (the shards saw different Settings rows)
- Settings › Permissions: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Language and region: walked by no shard (the shards saw different Settings rows)
- Settings › Format: walked by no shard (the shards saw different Settings rows)
- Settings › Privacy and security: walked by no shard (the shards saw different Settings rows)
- Settings › Help: walked by no shard (the shards saw different Settings rows)
- Settings › Plenty Software: walked by no shard (the shards saw different Settings rows)

# Shard 2 of 4
## dark

- `001.png` dark: first open 1
- `002.png` dark: first open 2
- `003.png` dark: first open 3
- `004.png` dark: Join Plenty Connect
- `005.png` dark: Join Plenty Connect › why the camera
  - (Android asked for the camera: Don't allow)
- `006.png` dark: Join Plenty Connect, the camera refused or none
  - Join Plenty Connect: Scan and Paste together; backed out to Plenty Connect
- `007.png` dark: main screen
- `008.png` dark: the Messages tab
  - Messages tab: pictured
- `009.png` dark: the Contacts tab
  - Contacts tab: pictured
- `010.png` dark: Settings
  - (shard 2 of 4: walks Voicemail, Blocking and scams, Notifications, Make it yours, About of Settings' 22 rows)
- `011.png` dark: Settings › Voicemail
  - Voicemail: opened Voicemail
- `012.png` dark: Settings › Voicemail › Voicemail messages
  - Voicemail messages: opened Voicemail messages
- `013.png` dark: Settings › Blocking and scams
  - Blocking and scams: opened Blocking and scams
- `014.png` dark: Settings › Blocking and scams › Blocked numbers
  - Blocked numbers: opened Blocked numbers
  - Import blocked numbers: opened another app or Android's own screen
- `015.png` dark: Settings › Blocking and scams › Blocked words
  - Blocked words: opened Blocked words
- `016.png` dark: Settings › Blocking and scams › Blocked words › Block (over the page)
  - Block: changed the page
- `017.png` dark: Settings › Blocking and scams › Block numbers not in contacts (switched)
  - Block numbers not in contacts: switched, then back
- `018.png` dark: Settings › Blocking and scams › Block hidden numbers (switched)
  - Block hidden numbers: switched, then back
- `019.png` dark: Settings › Blocking and scams › Silence unknown callers (switched)
  - Silence unknown callers: switched, then back
- `020.png` dark: Settings › Blocking and scams › Check calls and texts for scams (switched)
  - Check calls and texts for scams: switched, then back
- `021.png` dark: Settings › Blocking and scams › Send scam numbers to voicemail (switched)
  - Send scam numbers to voicemail: switched, then back
- `022.png` dark: Settings › Notifications
  - Notifications: opened Notifications
- `023.png` dark: Settings › Notifications › Sounds for people and groups
  - Sounds for people and groups: opened Sounds for people and groups
- `024.png` dark: Settings › Notifications › Muted conversations
  - Muted conversations: opened Muted conversations
  - Notification settings: opened another app or Android's own screen
- `025.png` dark: Settings › Make it yours
  - Make it yours: opened Make it yours
- `026.png` dark: Settings › Make it yours › Theme, True black (over the page)
  - Theme, True black: opened a dialog
- `027.png` dark: Settings › Make it yours › App colour (a list of 10)
  - App colour: opened a list of 10 choices
- `028.png` dark: Settings › Make it yours › Accent (a list of 10)
  - Accent: opened a list of 10 choices
- `029.png` dark: Settings › Make it yours › Same colours in every Plenty app (switched)
  - Same colours in every Plenty app: switched, then back
- `030.png` dark: Settings › Make it yours › Style, Plenty (over the page)
  - Style, Plenty: opened a dialog
- `031.png` dark: Settings › Make it yours › Corners, Round (over the page)
  - Corners, Round: opened a dialog
- `032.png` dark: Settings › Make it yours › Spacing, Normal (over the page)
  - Spacing, Normal: opened a dialog
- `033.png` dark: Settings › Make it yours › Names under the tabs, Always (over the page)
  - Names under the tabs, Always: opened a dialog
- `034.png` dark: Settings › About
  - About: opened About
- `035.png` dark: Settings › About › App version, 0.25.2 (over the page)
  - App version, 0.25.2: changed the page
- `036.png` dark: Settings › About › Core version, 0.35.0 (over the page)
  - Core version, 0.35.0: changed the page
  - Made by, Plenty Software: opened another app or Android's own screen
- `037.png` dark: Settings › About › What's new (over the page)
  - What's new: changed the page
  - (came back to About, not Settings)
  - (Back brought the walk to Settings again: carrying on)
  - Back from Voicemail messages: Voicemail messages › Voicemail › Settings › Calls, then out of the app
- adb's own failures, tried again: 0

# Coverage

22 top-level Settings rows, walked by 4 shards:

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
- Blocking and scams: shard 2
- Accounts: shard none
- Notifications: shard 2
- Permissions: shard none
- Make it yours: shard 2
- Accessibility: shard none
- Language and region: shard none
- Format: shard none
- Privacy and security: shard none
- Help: shard none
- About: shard 2
- Plenty Software: shard none

Every page walked (11): rows seen, walked, left on purpose:

- dark: Settings: 5 seen, 5 walked, 0 left
- dark: Settings › Voicemail: 3 seen, 1 walked, 2 left
- dark: Settings › Voicemail › Voicemail messages: 1 seen, 0 walked, 1 left
- dark: Settings › Blocking and scams: 9 seen, 8 walked, 1 left
- dark: Settings › Blocking and scams › Blocked numbers: 1 seen, 0 walked, 1 left
- dark: Settings › Blocking and scams › Blocked words: 2 seen, 1 walked, 1 left
- dark: Settings › Notifications: 4 seen, 3 walked, 1 left
- dark: Settings › Notifications › Sounds for people and groups: 1 seen, 0 walked, 1 left
- dark: Settings › Notifications › Muted conversations: 1 seen, 0 walked, 1 left
- dark: Settings › Make it yours: 19 seen, 8 walked, 11 left
- dark: Settings › About: 7 seen, 4 walked, 3 left
