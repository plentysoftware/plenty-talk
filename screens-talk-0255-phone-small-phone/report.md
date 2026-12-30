# Screens check: org.plentysoftware.phone.debug

## Problems

- shard 2 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 4 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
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
- Settings › Permissions: walked by no shard (the shards saw different Settings rows)
- Settings › Make it yours: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Language and region: walked by no shard (the shards saw different Settings rows)
- Settings › Format: walked by no shard (the shards saw different Settings rows)
- Settings › Help: walked by no shard (the shards saw different Settings rows)
- Settings › Plenty Software: walked by no shard (the shards saw different Settings rows)

# Shard 1 of 4
## small-phone

- `001.png` small-phone: first open 1
- `002.png` small-phone: first open 2
- `003.png` small-phone: first open 3
- `004.png` small-phone: Join Plenty Connect
- `005.png` small-phone: Join Plenty Connect › why the camera
  - (Android asked for the camera: Don't allow)
- `006.png` small-phone: Join Plenty Connect, the camera refused or none
  - Join Plenty Connect: Scan and Paste together; backed out to Plenty Connect
- `007.png` small-phone: main screen
- `008.png` small-phone: Settings
  - (shard 1 of 4: walks Privacy and security, About of Settings' 21 rows)
- `009.png` small-phone: Settings › Privacy and security
  - Privacy and security: opened Privacy and security
- `010.png` small-phone: Settings › Privacy and security › App lock, Off (a list of 16)
  - App lock, Off: opened a list of 16 choices
- `011.png` small-phone: Settings › Privacy and security › Hide from screenshots (switched)
  - Hide from screenshots: switched, then back
- `012.png` small-phone: Settings › Privacy and security › Lock the data on this phone. Off: this phone isn't joined (switched)
  - Lock the data on this phone. Off: this phone isn't joined: switched, then back
- `013.png` small-phone: Settings › Privacy and security › Lock the data on this phone. On (over the page)
  - Lock the data on this phone. On: opened a dialog
- `014.png` small-phone: Settings › Privacy and security › Lock the data on this phone (over the page)
  - Lock the data on this phone: opened a dialog
- `015.png` small-phone: Settings › About
  - About: opened About
- `016.png` small-phone: Settings › About › App version, 0.25.4 (over the page)
  - App version, 0.25.4: changed the page
- `017.png` small-phone: Settings › About › Core version, 0.35.1 (over the page)
  - Core version, 0.35.1: changed the page
  - Made by, Plenty Software: opened another app or Android's own screen
- `018.png` small-phone: Settings › About › What's new (over the page)
  - What's new: changed the page
  - (came back to About, not Settings)
  - (Back brought the walk to Settings again: carrying on)
  - Back from Privacy and security: Privacy and security › Settings › Calls, then out of the app
- adb's own failures, tried again: 0

# Coverage

21 top-level Settings rows, walked by 4 shards:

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
- Permissions: shard none
- Make it yours: shard none
- Accessibility: shard none
- Language and region: shard none
- Format: shard none
- Privacy and security: shard 1
- Help: shard none
- About: shard 1
- Plenty Software: shard none

Every page walked (3): rows seen, walked, left on purpose:

- small-phone: Settings: 4 seen, 2 walked, 2 left
- small-phone: Settings › Privacy and security: 22 seen, 5 walked, 17 left
- small-phone: Settings › About: 7 seen, 4 walked, 3 left
