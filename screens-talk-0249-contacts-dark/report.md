# Screens check: org.plentysoftware.contacts.debug

## Problems

- shard 1 of 2 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- dark: dark: Settings › Your data › Transfer between devices › Send to a device nearby (over the page): Send to a device nearby: its last line is one word alone ('nearby'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 014.png) (shard 1)
- shard 2 of 2 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- dark: dark: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 025.png) (shard 2)
- dark: dark: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Birthdays in Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 028.png) (shard 2)
- dark: dark: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 029.png) (shard 2)

# Shard 1 of 2
## dark

- `001.png` dark: first open 1
- `002.png` dark: first open 2
- `003.png` dark: Join Plenty Connect
- `004.png` dark: Join Plenty Connect › why the camera
  - (Android asked for the camera: Don't allow)
- `005.png` dark: Join Plenty Connect, the camera refused or none
  - Join Plenty Connect: Scan and Paste together; backed out to Plenty Connect
- `006.png` dark: main screen
- `007.png` dark: Settings
  - (shard 1 of 2: walks Plenty Connect, Your data, Backups, Recycle bin, Accounts, Accessibility, Format, Privacy and security, Help of Settings' 18 rows)
- `008.png` dark: Settings › Plenty Connect
  - Plenty Connect: opened Plenty Connect
- `009.png` dark: Settings › Plenty Connect › Join Plenty Connect
  - Join Plenty Connect: opened Join Plenty Connect (walked on its own above), then back
- `010.png` dark: Settings › Your data
  - Your data: opened Your data
- `011.png` dark: Settings › Your data › Choose what to export (over the page)
  - Choose what to export: changed the page
  - Choose what to import: opened another app or Android's own screen
- `012.png` dark: Settings › Your data › Transfer between devices
  - Transfer between devices: opened Move your data
  - Save to a folder: opened another app or Android's own screen
  - Share: opened another app or Android's own screen
- `013.png` dark: Settings › Your data › Transfer between devices › Send to a device nearby (over the page)
  - PROBLEM: dark: dark: Settings › Your data › Transfer between devices › Send to a device nearby (over the page): Send to a device nearby: its last line is one word alone ('nearby'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 014.png)

# Shard 2 of 2
## dark

- `001.png` dark: first open 1
- `002.png` dark: first open 2
- `003.png` dark: Join Plenty Connect
- `004.png` dark: Join Plenty Connect › why the camera
  - (Android asked for the camera: Don't allow)
- `005.png` dark: Join Plenty Connect, the camera refused or none
  - Join Plenty Connect: Scan and Paste together; backed out to Plenty Connect
- `006.png` dark: main screen
- `007.png` dark: Settings
  - (shard 2 of 2: walks Other ways to sync, Contacts, Blocking and scams, Notifications, Permissions, Make it yours, Language and region, About, Plenty Software of Settings' 18 rows)
- `008.png` dark: Settings › Other ways to sync
  - Other ways to sync: opened Other ways to sync
- `009.png` dark: Settings › Other ways to sync › Sync with another device, Off
  - Sync with another device, Off: opened Sync with another device
- `010.png` dark: Settings › Other ways to sync › Sync with another device, Off › Pair a device
  - Pair a device: opened Pair a device
- `011.png` dark: Settings › Other ways to sync › Sync through a folder, Off
  - Sync through a folder, Off: opened Sync through a folder
  - Choose folder, None: opened another app or Android's own screen
- `012.png` dark: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password (over the page)
  - Lock the sync files, With the backup password: opened a dialog
- `013.png` dark: Settings › Contacts
  - Contacts: opened Contacts
- `014.png` dark: Settings › Contacts › Tapping a contact, Opens their page (over the page)
  - Tapping a contact, Opens their page: opened a dialog
- `015.png` dark: Settings › Contacts › Use nickname first (switched)
  - Use nickname first: switched, then back
- `016.png` dark: Settings › Contacts › Name to show, First name (over the page)
  - Name to show, First name: opened a dialog
  - Import contacts from a file: opened another app or Android's own screen
- `017.png` dark: Settings › Contacts › Merge duplicate contacts (switched)
  - Merge duplicate contacts: switched, then back
- `018.png` dark: Settings › Contacts › Show private contacts (switched)
  - Show private contacts: switched, then back
- `019.png` dark: Settings › Contacts › Start names with surname (switched)
  - Start names with surname: switched, then back
- `020.png` dark: Settings › Contacts › Format phone numbers (switched)
  - Format phone numbers: switched, then back
- `021.png` dark: Settings › Contacts › Only contacts with numbers (switched)
  - Only contacts with numbers: switched, then back
- `022.png` dark: Settings › Contacts › Show contact photos (switched)
  - Show contact photos: switched, then back
- `023.png` dark: Settings › Contacts › Show numbers in the list (switched)
  - Show numbers in the list: switched, then back
- `024.png` dark: Settings › Contacts › Emergency contacts
  - PROBLEM: dark: dark: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 025.png)
  - Emergency contacts: opened Emergency contacts
  - Your phone's emergency information: opened another app or Android's own screen
- `026.png` dark: Settings › Contacts › People to check in on
  - People to check in on: opened People to check in on
- `027.png` dark: Settings › Contacts › Birthdays in Plenty Calendar (over the page)
  - PROBLEM: dark: dark: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Birthdays in Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 028.png)
  - PROBLEM: dark: dark: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 029.png)

# Coverage

0 top-level Settings rows, walked by 2 shards:


Every page walked (0): rows seen, walked, left on purpose:

