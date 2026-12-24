# Screens check: org.plentysoftware.contacts.debug

## Problems

- shard 2 of 3 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 3 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Other ways to sync: walked by no shard (the shards saw different Settings rows)
- Settings › Your data: walked by no shard (the shards saw different Settings rows)
- Settings › Recycle bin: walked by no shard (the shards saw different Settings rows)
- Settings › Contacts: walked by no shard (the shards saw different Settings rows)
- Settings › Accounts: walked by no shard (the shards saw different Settings rows)
- Settings › Notifications: walked by no shard (the shards saw different Settings rows)
- Settings › Make it yours: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Format: walked by no shard (the shards saw different Settings rows)
- Settings › Privacy and security: walked by no shard (the shards saw different Settings rows)
- Settings › About: walked by no shard (the shards saw different Settings rows)
- Settings › Plenty Software: walked by no shard (the shards saw different Settings rows)

# Shard 1 of 3
## large-text

- `001.png` large-text: first open 1
- `002.png` large-text: first open 2
- `003.png` large-text: Join Plenty Connect
- `004.png` large-text: Join Plenty Connect › why the camera
  - (Android asked for the camera: Don't allow)
- `005.png` large-text: Join Plenty Connect, the camera refused or none
  - Join Plenty Connect: Scan and Paste together; backed out to Plenty Connect
- `006.png` large-text: main screen
- `007.png` large-text: Settings
  - (shard 1 of 3: walks Plenty Connect, Backups, Blocking and scams, Permissions, Language and region, Help of Settings' 18 rows)
- `008.png` large-text: Settings › Plenty Connect
  - Plenty Connect: opened Plenty Connect
- `009.png` large-text: Settings › Plenty Connect › Join Plenty Connect
  - Join Plenty Connect: opened Join Plenty Connect (walked on its own above), then back
- `010.png` large-text: Settings › Backups
  - Backups: opened Backups
  - Backup folder, Not chosen: opened another app or Android's own screen
- `011.png` large-text: Settings › Backups › How often, Off (over the page)
  - How often, Off: opened a dialog
- `012.png` large-text: Settings › Backups › Keep, The newest 7 (a list of 9)
  - Keep, The newest 7: opened a list of 9 choices
- `013.png` large-text: Settings › Backups › Password for backups (over the page)
  - Password for backups: opened a dialog
  - Back up now, Never: opened another app or Android's own screen
- `014.png` large-text: Settings › Blocking and scams
  - Blocking and scams: opened Blocking and scams
- `015.png` large-text: Settings › Blocking and scams › Blocked numbers
  - Blocked numbers: opened Blocked numbers
  - Import blocked numbers: opened another app or Android's own screen
- `016.png` large-text: Settings › Blocking and scams › Block numbers not in contacts (switched)
  - Block numbers not in contacts: switched, then back
- `017.png` large-text: Settings › Blocking and scams › Block hidden numbers (switched)
  - Block hidden numbers: switched, then back
- `018.png` large-text: Settings › Permissions
  - Permissions: opened Permissions
  - Contacts, Not allowed: opened another app or Android's own screen
  - Notifications, Allowed: opened another app or Android's own screen
  - App permissions: opened another app or Android's own screen
- `019.png` large-text: Settings › Language and region
  - Language and region: opened Language and region
- `020.png` large-text: Settings › Language and region › Language, English (over the page)
  - Language, English: opened a dialog
- `021.png` large-text: Settings › Language and region › Region, As the phone: Australia (a list of 9)
  - Region, As the phone: Australia: opened a list of 9 choices
- `022.png` large-text: Settings › Help
  - Help: opened Help
- `023.png` large-text: Settings › Help › How do I make Talk my phone and texting app? (over the page)
  - How do I make Talk my phone and texting app?: changed the page
- `024.png` large-text: Settings › Help › Where are my calls, texts and contacts? (over the page)
  - Where are my calls, texts and contacts?: changed the page
- `025.png` large-text: Settings › Help › Is it really free? What's the catch? (over the page)
  - Is it really free? What's the catch?: changed the page
- `026.png` large-text: Settings › Help › Do I need a server or an account? (over the page)
  - Do I need a server or an account?: changed the page
- `027.png` large-text: Settings › Help › How do I keep my things safe? (over the page)
  - How do I keep my things safe?: changed the page
- `028.png` large-text: Settings › Help › How do I get updates? (over the page)
  - How do I get updates?: changed the page
  - More help on the web: opened another app or Android's own screen

# Coverage

18 top-level Settings rows, walked by 3 shards:

- Plenty Connect: shard 1
- Other ways to sync: shard none
- Your data: shard none
- Backups: shard 1
- Recycle bin: shard none
- Contacts: shard none
- Blocking and scams: shard 1
- Accounts: shard none
- Notifications: shard none
- Permissions: shard 1
- Make it yours: shard none
- Accessibility: shard none
- Language and region: shard 1
- Format: shard none
- Privacy and security: shard none
- Help: shard 1
- About: shard none
- Plenty Software: shard none

Every page walked (8): rows seen, walked, left on purpose:

- large-text: Settings: 8 seen, 6 walked, 2 left
- large-text: Settings › Plenty Connect: 2 seen, 1 walked, 1 left
- large-text: Settings › Backups: 15 seen, 5 walked, 10 left
- large-text: Settings › Blocking and scams: 5 seen, 4 walked, 1 left
- large-text: Settings › Blocking and scams › Blocked numbers: 1 seen, 0 walked, 1 left
- large-text: Settings › Permissions: 4 seen, 3 walked, 1 left
- large-text: Settings › Language and region: 12 seen, 2 walked, 10 left
- large-text: Settings › Help: 9 seen, 7 walked, 2 left
