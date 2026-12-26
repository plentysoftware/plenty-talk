# Screens check: org.plentysoftware.contacts.debug

## Problems

- shard 1 of 2 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 2 of 2 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- normal: normal: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 025.png) (shard 2)

# Shard 2 of 2
## normal

- `001.png` normal: first open 1
- `002.png` normal: first open 2
- `003.png` normal: Join Plenty Connect
- `004.png` normal: Join Plenty Connect › why the camera
  - (Android asked for the camera: Don't allow)
- `005.png` normal: Join Plenty Connect, the camera refused or none
  - Join Plenty Connect: Scan and Paste together; backed out to Plenty Connect
- `006.png` normal: main screen
- `007.png` normal: Settings
  - (shard 2 of 2: walks Other ways to sync, Contacts, Blocking and scams, Notifications, Permissions, Make it yours, Language and region, About, Plenty Software of Settings' 18 rows)
- `008.png` normal: Settings › Other ways to sync
  - Other ways to sync: opened Other ways to sync
- `009.png` normal: Settings › Other ways to sync › Sync with another device, Off
  - Sync with another device, Off: opened Sync with another device
- `010.png` normal: Settings › Other ways to sync › Sync with another device, Off › Pair a device
  - Pair a device: opened Pair a device
- `011.png` normal: Settings › Other ways to sync › Sync through a folder, Off
  - Sync through a folder, Off: opened Sync through a folder
  - Choose folder, None: opened another app or Android's own screen
- `012.png` normal: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password (over the page)
  - Lock the sync files, With the backup password: opened a dialog
- `013.png` normal: Settings › Contacts
  - Contacts: opened Contacts
- `014.png` normal: Settings › Contacts › Tapping a contact, Opens their page (over the page)
  - Tapping a contact, Opens their page: opened a dialog
- `015.png` normal: Settings › Contacts › Use nickname first (switched)
  - Use nickname first: switched, then back
- `016.png` normal: Settings › Contacts › Name to show, First name (over the page)
  - Name to show, First name: opened a dialog
  - Import contacts from a file: opened another app or Android's own screen
- `017.png` normal: Settings › Contacts › Merge duplicate contacts (switched)
  - Merge duplicate contacts: switched, then back
- `018.png` normal: Settings › Contacts › Show private contacts (switched)
  - Show private contacts: switched, then back
- `019.png` normal: Settings › Contacts › Start names with surname (switched)
  - Start names with surname: switched, then back
- `020.png` normal: Settings › Contacts › Format phone numbers (switched)
  - Format phone numbers: switched, then back
- `021.png` normal: Settings › Contacts › Only contacts with numbers (switched)
  - Only contacts with numbers: switched, then back
- `022.png` normal: Settings › Contacts › Show contact photos (switched)
  - Show contact photos: switched, then back
- `023.png` normal: Settings › Contacts › Show numbers in the list (switched)
  - Show numbers in the list: switched, then back
- `024.png` normal: Settings › Contacts › Emergency contacts
  - PROBLEM: normal: normal: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 025.png)

# Coverage

0 top-level Settings rows, walked by 2 shards:


Every page walked (0): rows seen, walked, left on purpose:

