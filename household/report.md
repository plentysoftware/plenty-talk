# Screens check: org.plentysoftware.talk.debug

## Problems

- shard 1 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 2 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Plenty Connect: walked by no shard (the shards saw different Settings rows)
- Settings › Other ways to sync: walked by no shard (the shards saw different Settings rows)
- Settings › Your data: walked by no shard (the shards saw different Settings rows)
- Settings › Backups: walked by no shard (the shards saw different Settings rows)
- Settings › Tabs: walked by no shard (the shards saw different Settings rows)
- Settings › Calls and dialpad: walked by no shard (the shards saw different Settings rows)
- Settings › Voicemail: walked by no shard (the shards saw different Settings rows)
- Settings › Messages: walked by no shard (the shards saw different Settings rows)
- Settings › Blocking and scams: walked by no shard (the shards saw different Settings rows)
- Settings › Accounts: walked by no shard (the shards saw different Settings rows)
- Settings › Notifications: walked by no shard (the shards saw different Settings rows)
- Settings › Permissions: walked by no shard (the shards saw different Settings rows)
- Settings › Make it yours: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Language and region: walked by no shard (the shards saw different Settings rows)
- Settings › Format: walked by no shard (the shards saw different Settings rows)
- Settings › Help: walked by no shard (the shards saw different Settings rows)
- Settings › About: walked by no shard (the shards saw different Settings rows)

# Shard 4 of 4
## normal

- `001.png` normal: joining
- `002.png` normal: first open 1
- `003.png` normal: first open 2
- `004.png` normal: first open 3
- `005.png` normal: main screen
- `006.png` normal: the Messages tab
  - Messages tab: pictured
- `007.png` normal: the Contacts tab
  - Contacts tab: pictured
- `008.png` normal: Settings
  - (shard 4 of 4: walks Recycle bin, Contacts, Privacy and security, Plenty Software of Settings' 22 rows)
- `009.png` normal: Settings › Recycle bin
  - Recycle bin: opened Recycle bin
  - Use the recycle bin: already the chosen one: tapped again, nothing to change
- `010.png` normal: Settings › Contacts
  - Contacts: opened Contacts
- `011.png` normal: Settings › Contacts › Tapping a contact, Opens their page (over the page)
  - Tapping a contact, Opens their page: opened a dialog
- `012.png` normal: Settings › Contacts › Use nickname first (switched)
  - Use nickname first: switched, then back
- `013.png` normal: Settings › Contacts › Name to show, First name (over the page)
  - Name to show, First name: opened a dialog
  - Import contacts from a file: opened another app or Android's own screen
- `014.png` normal: Settings › Contacts › Merge duplicate contacts (switched)
  - Merge duplicate contacts: switched, then back
- `015.png` normal: Settings › Contacts › Show private contacts (switched)
  - Show private contacts: switched, then back
- `016.png` normal: Settings › Contacts › Start names with surname (switched)
  - Start names with surname: switched, then back
- `017.png` normal: Settings › Contacts › Format phone numbers (switched)
  - Format phone numbers: switched, then back
- `018.png` normal: Settings › Contacts › Only contacts with numbers (switched)
  - Only contacts with numbers: switched, then back
- `019.png` normal: Settings › Contacts › Show contact photos (switched)
  - Show contact photos: switched, then back
- `020.png` normal: Settings › Contacts › Show numbers in the list (switched)
  - Show numbers in the list: switched, then back
- `021.png` normal: Settings › Contacts › Emergency contacts
  - Emergency contacts: opened Emergency contacts
  - Emergency information on your phone: opened another app or Android's own screen
- `022.png` normal: Settings › Contacts › People to check in on
  - People to check in on: opened People to check in on
- `023.png` normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page)
  - Birthdays in Plenty Calendar: opened a dialog
- `024.png` normal: Settings › Contacts › Find duplicates
  - Find duplicates: opened Find duplicates
- `025.png` normal: Settings › Privacy and security
  - Privacy and security: opened Privacy and security
- `026.png` normal: Settings › Privacy and security › App lock, Off (a list of 16)
  - App lock, Off: opened a list of 16 choices
- `027.png` normal: Settings › Privacy and security › Hide from screenshots (switched)
  - Hide from screenshots: switched, then back
  - Plenty Software: opened another app or Android's own screen
  - Back from Emergency contacts: Emergency contacts › Contacts › Settings › Calls, then out of the app

### normal: choices already chosen, tapped again (1)

- normal: Settings › Recycle bin › Use the recycle bin

# Coverage

22 top-level Settings rows, walked by 4 shards:

- Plenty Connect: shard none
- Other ways to sync: shard none
- Your data: shard none
- Backups: shard none
- Recycle bin: shard 4
- Tabs: shard none
- Calls and dialpad: shard none
- Voicemail: shard none
- Messages: shard none
- Contacts: shard 4
- Blocking and scams: shard none
- Accounts: shard none
- Notifications: shard none
- Permissions: shard none
- Make it yours: shard none
- Accessibility: shard none
- Language and region: shard none
- Format: shard none
- Privacy and security: shard 4
- Help: shard none
- About: shard none
- Plenty Software: shard 4

Every page walked (7): rows seen, walked, left on purpose:

- normal: Settings: 4 seen, 4 walked, 0 left
- normal: Settings › Recycle bin: 3 seen, 1 walked, 2 left
- normal: Settings › Contacts: 16 seen, 15 walked, 1 left
- normal: Settings › Contacts › Emergency contacts: 2 seen, 1 walked, 1 left
- normal: Settings › Contacts › People to check in on: 1 seen, 0 walked, 1 left
- normal: Settings › Contacts › Find duplicates: 1 seen, 0 walked, 1 left
- normal: Settings › Privacy and security: 19 seen, 2 walked, 17 left

# After a reinstall, joined again
# Screens check: 

## Problems

- shard 1 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 2 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 4 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)

# Coverage

0 top-level Settings rows, walked by 4 shards:


Every page walked (0): rows seen, walked, left on purpose:


## Server log (shard 1)
```
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
listening http://127.0.0.1:18990
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
```

## Server log (shard 2)
```
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
listening http://127.0.0.1:18990
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
```

## Server log (shard 3)
```
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
listening http://127.0.0.1:18990
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
```

## Server log (shard 4)
```
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
listening http://127.0.0.1:18990
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
```
