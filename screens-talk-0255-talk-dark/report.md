# Screens check: org.plentysoftware.talk.debug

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
- Settings › Texts: walked by no shard (the shards saw different Settings rows)
- Settings › Contact list: walked by no shard (the shards saw different Settings rows)
- Settings › Blocking and scams: walked by no shard (the shards saw different Settings rows)
- Settings › Accounts: walked by no shard (the shards saw different Settings rows)
- Settings › Notifications: walked by no shard (the shards saw different Settings rows)
- Settings › Make it yours: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Format: walked by no shard (the shards saw different Settings rows)
- Settings › Privacy and security: walked by no shard (the shards saw different Settings rows)
- Settings › About: walked by no shard (the shards saw different Settings rows)

# Shard 1 of 4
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
  - (shard 1 of 4: walks Permissions, Language and region, Help, Plenty Software of Settings' 22 rows)
- `011.png` dark: Settings › Permissions
  - Permissions: opened Permissions
  - Contacts, Not allowed: opened another app or Android's own screen
  - Phone, Not allowed: opened another app or Android's own screen
  - Texts, Not allowed: opened another app or Android's own screen
  - Notifications, Allowed: opened another app or Android's own screen
  - Nearby devices, Not allowed: opened another app or Android's own screen
  - App permissions: opened another app or Android's own screen
- `012.png` dark: Settings › Language and region
  - Language and region: opened Language and region
- `013.png` dark: Settings › Language and region › Language, English (over the page)
  - Language, English: opened a dialog
- `014.png` dark: Settings › Language and region › Region, As the phone: Australia (a list of 9)
  - Region, As the phone: Australia: opened a list of 9 choices
- `015.png` dark: Settings › Help
  - Help: opened Help
- `016.png` dark: Settings › Help › How do I make Talk my phone and texting app? (over the page)
  - How do I make Talk my phone and texting app?: changed the page
- `017.png` dark: Settings › Help › Where are my calls, texts and contacts? (over the page)
  - Where are my calls, texts and contacts?: changed the page
- `018.png` dark: Settings › Help › How does the scam check work? (over the page)
  - How does the scam check work?: changed the page
- `019.png` dark: Settings › Help › Why can't I play my voicemail here? (over the page)
  - Why can't I play my voicemail here?: changed the page
- `020.png` dark: Settings › Help › How do I get updates? (over the page)
  - How do I get updates?: changed the page
- `021.png` dark: Settings › Help › Is it really free? What's the catch? (over the page)
  - Is it really free? What's the catch?: changed the page
- `022.png` dark: Settings › Help › Do I need a server or an account? (over the page)
  - Do I need a server or an account?: changed the page
- `023.png` dark: Settings › Help › How do I keep my things safe? (over the page)
  - How do I keep my things safe?: changed the page
  - More help on the web: opened another app or Android's own screen
  - Plenty Software: opened another app or Android's own screen
  - Back from Permissions: Permissions › Settings › Calls, then out of the app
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
- Voicemail: shard none
- Texts: shard none
- Contact list: shard none
- Blocking and scams: shard none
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
- Plenty Software: shard 1

Every page walked (4): rows seen, walked, left on purpose:

- dark: Settings: 6 seen, 4 walked, 2 left
- dark: Settings › Permissions: 8 seen, 6 walked, 2 left
- dark: Settings › Language and region: 12 seen, 2 walked, 10 left
- dark: Settings › Help: 11 seen, 9 walked, 2 left
