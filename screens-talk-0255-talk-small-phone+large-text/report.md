# Screens check: org.plentysoftware.talk.debug

## Problems

- shard 1 of 5 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 5 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 4 of 5 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 5 of 5 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Plenty Connect: walked by no shard (the shards saw different Settings rows)
- Settings › Other ways to sync: walked by no shard (the shards saw different Settings rows)
- Settings › Your data: walked by no shard (the shards saw different Settings rows)
- Settings › Backups: walked by no shard (the shards saw different Settings rows)
- Settings › Tabs: walked by no shard (the shards saw different Settings rows)
- Settings › Calls and dialpad: walked by no shard (the shards saw different Settings rows)
- Settings › Voicemail: walked by no shard (the shards saw different Settings rows)
- Settings › Texts: walked by no shard (the shards saw different Settings rows)
- Settings › Contact list: walked by no shard (the shards saw different Settings rows)
- Settings › Blocking and scams: walked by no shard (the shards saw different Settings rows)
- Settings › Notifications: walked by no shard (the shards saw different Settings rows)
- Settings › Permissions: walked by no shard (the shards saw different Settings rows)
- Settings › Make it yours: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Language and region: walked by no shard (the shards saw different Settings rows)
- Settings › Format: walked by no shard (the shards saw different Settings rows)
- Settings › Privacy and security: walked by no shard (the shards saw different Settings rows)
- Settings › About: walked by no shard (the shards saw different Settings rows)

# Shard 2 of 5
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
  - (shard 2 of 5: walks Recycle bin, Accounts, Help, Plenty Software of Settings' 22 rows)
- `009.png` small-phone+large-text: Settings › Recycle bin
  - Recycle bin: opened Recycle bin
- `010.png` small-phone+large-text: Settings › Recycle bin › More options (over the page)
  - More options: opened a dialog
  - Use the recycle bin: already the chosen one: tapped again, nothing to change
- `011.png` small-phone+large-text: Settings › Accounts
  - Accounts: opened Accounts
- `012.png` small-phone+large-text: Settings › Accounts › This phone, 0 shown (over the page)
  - This phone, 0 shown: changed the page
- `013.png` small-phone+large-text: Settings › Accounts › This phone, Hidden (over the page)
  - This phone, Hidden: changed the page
- `014.png` small-phone+large-text: Settings › Accounts › New contacts go to, This phone (over the page)
  - New contacts go to, This phone: opened a dialog
- `015.png` small-phone+large-text: Settings › Help
  - Help: opened Help
- `016.png` small-phone+large-text: Settings › Help › How do I make Talk my phone and texting app? (over the page)
  - How do I make Talk my phone and texting app?: changed the page
- `017.png` small-phone+large-text: Settings › Help › Where are my calls, texts and contacts? (over the page)
  - Where are my calls, texts and contacts?: changed the page
- `018.png` small-phone+large-text: Settings › Help › How does the scam check work? (over the page)
  - How does the scam check work?: changed the page
- `019.png` small-phone+large-text: Settings › Help › Why can't I play my voicemail here? (over the page)
  - Why can't I play my voicemail here?: changed the page
- `020.png` small-phone+large-text: Settings › Help › How do I keep my things safe? (over the page)
  - How do I keep my things safe?: changed the page
- `021.png` small-phone+large-text: Settings › Help › Is it really free? What's the catch? (over the page)
  - Is it really free? What's the catch?: changed the page
- `022.png` small-phone+large-text: Settings › Help › Do I need a server or an account? (over the page)
  - Do I need a server or an account?: changed the page
- `023.png` small-phone+large-text: Settings › Help › How do I get updates? (over the page)
  - How do I get updates?: changed the page
  - More help on the web: opened another app or Android's own screen
  - Plenty Software: opened another app or Android's own screen
  - Back from Recycle bin: Recycle bin › Settings › Calls, then out of the app

### small-phone+large-text: choices already chosen, tapped again (1)

- small-phone+large-text: Settings › Recycle bin › Use the recycle bin
- adb's own failures, tried again: 0

# Coverage

22 top-level Settings rows, walked by 5 shards:

- Plenty Connect: shard none
- Other ways to sync: shard none
- Your data: shard none
- Backups: shard none
- Recycle bin: shard 2
- Tabs: shard none
- Calls and dialpad: shard none
- Voicemail: shard none
- Texts: shard none
- Contact list: shard none
- Blocking and scams: shard none
- Accounts: shard 2
- Notifications: shard none
- Permissions: shard none
- Make it yours: shard none
- Accessibility: shard none
- Language and region: shard none
- Format: shard none
- Privacy and security: shard none
- Help: shard 2
- About: shard none
- Plenty Software: shard 2

Every page walked (4): rows seen, walked, left on purpose:

- small-phone+large-text: Settings: 4 seen, 4 walked, 0 left
- small-phone+large-text: Settings › Recycle bin: 4 seen, 2 walked, 2 left
- small-phone+large-text: Settings › Accounts: 4 seen, 3 walked, 1 left
- small-phone+large-text: Settings › Help: 11 seen, 9 walked, 2 left
