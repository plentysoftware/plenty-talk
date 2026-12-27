# Screens check: org.plentysoftware.messages.debug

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
  - (shard 1 of 4: walks Texts, Privacy and security, About of Settings' 20 rows)
- `009.png` normal: Settings › Texts
  - Texts: opened Texts
- `010.png` normal: Settings › Texts › Show character count (switched)
  - Show character count: switched, then back
- `011.png` normal: Settings › Texts › Use simple characters (switched)
  - Use simple characters: switched, then back
- `012.png` normal: Settings › Texts › Enter key sends (switched)
  - Enter key sends: switched, then back
- `013.png` normal: Settings › Texts › Delivery reports (switched)
  - Delivery reports: switched, then back
- `014.png` normal: Settings › Texts › Send long texts as picture messages (switched)
  - Send long texts as picture messages: switched, then back
- `015.png` normal: Settings › Texts › Send group texts as picture messages (switched)
  - Send group texts as picture messages: switched, then back
- `016.png` normal: Settings › Texts › As big as my carrier allows (switched)
  - As big as my carrier allows: switched, then back
- `017.png` normal: Settings › Texts › Message preview, First line (over the page)
  - Message preview, First line: opened a dialog
- `018.png` normal: Settings › Texts › On the lock screen, Everything (as the phone's own setting allows) (over the page)
  - On the lock screen, Everything (as the phone's own setting allows): opened a dialog
- `019.png` normal: Settings › Texts › Copy button for codes (switched)
  - Copy button for codes: switched, then back
- `020.png` normal: Settings › Texts › Tidy away codes after a day (switched)
  - Tidy away codes after a day: switched, then back
- `021.png` normal: Settings › Texts › Offer quick replies (switched)
  - Offer quick replies: switched, then back
- `022.png` normal: Settings › Texts › Quick replies
  - Quick replies: opened Quick replies
- `023.png` normal: Settings › Texts › Quick replies › Add (over the page)
  - Add: changed the page
- `024.png` normal: Settings › Texts › Quick replies › On my way, (over the page)
  - On my way,: changed the page
- `025.png` normal: Settings › Texts › Quick replies › Running late, be there soon, (over the page)
  - Running late, be there soon,: changed the page
- `026.png` normal: Settings › Texts › Quick replies › Move down (over the page)
  - Move down: changed the page
- `027.png` normal: Settings › Texts › Quick replies › Move up (over the page)
  - Move up: changed the page
- `028.png` normal: Settings › Texts › Quick replies › Sounds good, (over the page)
  - Sounds good,: opened a dialog
- `029.png` normal: Settings › Texts › Quick replies › Thanks!, (over the page)
  - Thanks!,: changed the page
- `030.png` normal: Settings › Texts › Archived conversations
  - Archived conversations: opened Archived conversations
- `031.png` normal: Settings › Texts › Keep chats archived (switched)
  - Keep chats archived: switched, then back
- `032.png` normal: Settings › Texts › Use the recycle bin (switched)
  - Use the recycle bin: switched, then back
- `033.png` normal: Settings › Privacy and security
  - Privacy and security: opened Privacy and security
- `034.png` normal: Settings › Privacy and security › App lock, Off (a list of 16)
  - App lock, Off: opened a list of 16 choices
- `035.png` normal: Settings › Privacy and security › Hide from screenshots (switched)
  - Hide from screenshots: switched, then back
- `036.png` normal: Settings › About
  - About: opened About
- `037.png` normal: Settings › About › App version, 0.25.0 (over the page)
  - App version, 0.25.0: changed the page
- `038.png` normal: Settings › About › Core version, 0.34.9 (over the page)
  - Core version, 0.34.9: changed the page
  - Made by, Plenty Software: opened another app or Android's own screen
  - What's new: opened another app or Android's own screen
  - Privacy: opened another app or Android's own screen
  - Back from Quick replies: Quick replies › Texts › Settings › Messages, then out of the app

# Coverage

20 top-level Settings rows, walked by 4 shards:

- Plenty Connect: shard none
- Other ways to sync: shard none
- Your data: shard none
- Backups: shard none
- Recycle bin: shard none
- Tabs: shard none
- Texts: shard 1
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

Every page walked (6): rows seen, walked, left on purpose:

- normal: Settings: 5 seen, 3 walked, 2 left
- normal: Settings › Texts: 17 seen, 16 walked, 1 left
- normal: Settings › Texts › Quick replies: 10 seen, 7 walked, 3 left
- normal: Settings › Texts › Archived conversations: 1 seen, 0 walked, 1 left
- normal: Settings › Privacy and security: 19 seen, 2 walked, 17 left
- normal: Settings › About: 8 seen, 5 walked, 3 left
