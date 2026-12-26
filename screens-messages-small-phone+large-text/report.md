# Screens check: org.plentysoftware.messages.debug

## Problems

- shard 1 of 3 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 2 of 3 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Plenty Connect: walked by no shard (the shards saw different Settings rows)
- Settings › Other ways to sync: walked by no shard (the shards saw different Settings rows)
- Settings › Your data: walked by no shard (the shards saw different Settings rows)
- Settings › Tabs: walked by no shard (the shards saw different Settings rows)
- Settings › Messages: walked by no shard (the shards saw different Settings rows)
- Settings › Contacts: walked by no shard (the shards saw different Settings rows)
- Settings › Accounts: walked by no shard (the shards saw different Settings rows)
- Settings › Permissions: walked by no shard (the shards saw different Settings rows)
- Settings › Make it yours: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Language and region: walked by no shard (the shards saw different Settings rows)
- Settings › Privacy and security: walked by no shard (the shards saw different Settings rows)
- Settings › Help: walked by no shard (the shards saw different Settings rows)
- Settings › About: walked by no shard (the shards saw different Settings rows)

# Shard 3 of 3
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
  - (shard 3 of 3: walks Backups, Recycle bin, Blocking and scams, Notifications, Format, Plenty Software of Settings' 20 rows)
- `009.png` small-phone+large-text: Settings › Backups
  - Backups: opened Backups
  - Backup folder, Not chosen: opened another app or Android's own screen
- `010.png` small-phone+large-text: Settings › Backups › How often, Off (over the page)
  - How often, Off: opened a dialog
- `011.png` small-phone+large-text: Settings › Backups › Keep, The newest 7 (a list of 9)
  - Keep, The newest 7: opened a list of 9 choices
- `012.png` small-phone+large-text: Settings › Backups › Password for backups (over the page)
  - Password for backups: opened a dialog
  - Back up now, Never: opened another app or Android's own screen
- `013.png` small-phone+large-text: Settings › Recycle bin
  - Recycle bin: opened Recycle bin
  - Use the recycle bin: already the chosen one: tapped again, nothing to change
- `014.png` small-phone+large-text: Settings › Blocking and scams
  - Blocking and scams: opened Blocking and scams
- `015.png` small-phone+large-text: Settings › Blocking and scams › Blocked numbers
  - Blocked numbers: opened Blocked numbers
  - Import blocked numbers: opened another app or Android's own screen
- `016.png` small-phone+large-text: Settings › Blocking and scams › Blocked words
  - Blocked words: opened Blocked words
- `017.png` small-phone+large-text: Settings › Blocking and scams › Blocked words › Block (over the page)
  - Block: changed the page
- `018.png` small-phone+large-text: Settings › Blocking and scams › Block numbers not in contacts (switched)
  - Block numbers not in contacts: switched, then back
- `019.png` small-phone+large-text: Settings › Blocking and scams › Block hidden numbers (switched)
  - Block hidden numbers: switched, then back
- `020.png` small-phone+large-text: Settings › Blocking and scams › Check calls and texts for scams (switched)
  - Check calls and texts for scams: switched, then back
- `021.png` small-phone+large-text: Settings › Blocking and scams › Send scam numbers to voicemail (switched)
  - Send scam numbers to voicemail: switched, then back
- `022.png` small-phone+large-text: Settings › Notifications
  - Notifications: opened Notifications
- `023.png` small-phone+large-text: Settings › Notifications › Sounds for people and groups
  - Sounds for people and groups: opened Sounds for people and groups
- `024.png` small-phone+large-text: Settings › Notifications › Muted conversations
  - Muted conversations: opened Muted conversations
  - Notification settings: opened another app or Android's own screen
- `025.png` small-phone+large-text: Settings › Format
  - Format: opened Format
- `026.png` small-phone+large-text: Settings › Format › Date format, Region default: 26/12/2026 (a list of 9)
  - Date format, Region default: 26/12/2026: opened a list of 9 choices
- `027.png` small-phone+large-text: Settings › Format › Time format, Region default: 12-hour (over the page)
  - Time format, Region default: 12-hour: opened a dialog
  - Plenty Software: opened another app or Android's own screen
  - Back from Blocked numbers: Blocked numbers › Blocking and scams › Settings › Messages, then out of the app

### small-phone+large-text: choices already chosen, tapped again (1)

- small-phone+large-text: Settings › Recycle bin › Use the recycle bin

# Coverage

20 top-level Settings rows, walked by 3 shards:

- Plenty Connect: shard none
- Other ways to sync: shard none
- Your data: shard none
- Backups: shard 3
- Recycle bin: shard 3
- Tabs: shard none
- Messages: shard none
- Contacts: shard none
- Blocking and scams: shard 3
- Accounts: shard none
- Notifications: shard 3
- Permissions: shard none
- Make it yours: shard none
- Accessibility: shard none
- Language and region: shard none
- Format: shard 3
- Privacy and security: shard none
- Help: shard none
- About: shard none
- Plenty Software: shard 3

Every page walked (10): rows seen, walked, left on purpose:

- small-phone+large-text: Settings: 6 seen, 6 walked, 0 left
- small-phone+large-text: Settings › Backups: 15 seen, 5 walked, 10 left
- small-phone+large-text: Settings › Recycle bin: 3 seen, 1 walked, 2 left
- small-phone+large-text: Settings › Blocking and scams: 8 seen, 7 walked, 1 left
- small-phone+large-text: Settings › Blocking and scams › Blocked numbers: 1 seen, 0 walked, 1 left
- small-phone+large-text: Settings › Blocking and scams › Blocked words: 2 seen, 1 walked, 1 left
- small-phone+large-text: Settings › Notifications: 4 seen, 3 walked, 1 left
- small-phone+large-text: Settings › Notifications › Sounds for people and groups: 1 seen, 0 walked, 1 left
- small-phone+large-text: Settings › Notifications › Muted conversations: 1 seen, 0 walked, 1 left
- small-phone+large-text: Settings › Format: 12 seen, 2 walked, 10 left
