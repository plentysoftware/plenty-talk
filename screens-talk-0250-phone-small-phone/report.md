# Screens check: org.plentysoftware.phone.debug

## Problems

- shard 2 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 3 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- shard 4 of 4 didn't finish (no exit.txt: its job was stopped or its emulator never started)
- Settings › Other ways to sync: walked by no shard (the shards saw different Settings rows)
- Settings › Your data: walked by no shard (the shards saw different Settings rows)
- Settings › Backups: walked by no shard (the shards saw different Settings rows)
- Settings › Recycle bin: walked by no shard (the shards saw different Settings rows)
- Settings › Tabs: walked by no shard (the shards saw different Settings rows)
- Settings › Voicemail: walked by no shard (the shards saw different Settings rows)
- Settings › Contact list: walked by no shard (the shards saw different Settings rows)
- Settings › Blocking and scams: walked by no shard (the shards saw different Settings rows)
- Settings › Notifications: walked by no shard (the shards saw different Settings rows)
- Settings › Make it yours: walked by no shard (the shards saw different Settings rows)
- Settings › Accessibility: walked by no shard (the shards saw different Settings rows)
- Settings › Language and region: walked by no shard (the shards saw different Settings rows)
- Settings › Format: walked by no shard (the shards saw different Settings rows)
- Settings › Privacy and security: walked by no shard (the shards saw different Settings rows)
- Settings › Help: walked by no shard (the shards saw different Settings rows)
- Settings › About: walked by no shard (the shards saw different Settings rows)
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
  - (shard 1 of 4: walks Plenty Connect, Calls and dialpad, Accounts, Permissions of Settings' 21 rows)
- `009.png` small-phone: Settings › Plenty Connect
  - Plenty Connect: opened Plenty Connect
- `010.png` small-phone: Settings › Plenty Connect › Join Plenty Connect
  - Join Plenty Connect: opened Join Plenty Connect (walked on its own above), then back
- `011.png` small-phone: Settings › Calls and dialpad
  - Calls and dialpad: opened Calls and dialpad
- `012.png` small-phone: Settings › Calls and dialpad › Show "Needs you" (switched)
  - Show "Needs you": switched, then back
- `013.png` small-phone: Settings › Calls and dialpad › Group calls from the same person (switched)
  - Group calls from the same person: switched, then back
- `014.png` small-phone: Settings › Calls and dialpad › Ask before calling (switched)
  - Ask before calling: switched, then back
- `015.png` small-phone: Settings › Calls and dialpad › Turn the screen off at your ear (switched)
  - Turn the screen off at your ear: switched, then back
- `016.png` small-phone: Settings › Calls and dialpad › Tap to answer (switched)
  - Tap to answer: switched, then back
- `017.png` small-phone: Settings › Calls and dialpad › Incoming calls full screen (switched)
  - Incoming calls full screen: switched, then back
- `018.png` small-phone: Settings › Calls and dialpad › Speed dial
  - Speed dial: opened Speed dial
- `019.png` small-phone: Settings › Calls and dialpad › Speed dial › Set (over the page)
  - Set: changed the page
- `020.png` small-phone: Settings › Calls and dialpad › Speed dial › 2, Not set
  - 2, Not set: opened Speed dial 2
- `021.png` small-phone: Settings › Calls and dialpad › Speed dial › 3, Not set
  - 3, Not set: opened Speed dial 3
- `022.png` small-phone: Settings › Calls and dialpad › Speed dial › 4, Not set
  - 4, Not set: opened Speed dial 4
- `023.png` small-phone: Settings › Calls and dialpad › Speed dial › 5, Not set
  - 5, Not set: opened Speed dial 5
- `024.png` small-phone: Settings › Calls and dialpad › Speed dial › 6, Not set
  - 6, Not set: opened Speed dial 6
- `025.png` small-phone: Settings › Calls and dialpad › Speed dial › 7, Not set
  - 7, Not set: opened Speed dial 7
- `026.png` small-phone: Settings › Calls and dialpad › Speed dial › 8, Not set
  - 8, Not set: opened Speed dial 8
- `027.png` small-phone: Settings › Calls and dialpad › Speed dial › 9, Not set
  - 9, Not set: opened Speed dial 9
- `028.png` small-phone: Settings › Calls and dialpad › Open the dialpad when the app opens (switched)
  - Open the dialpad when the app opens: switched, then back
- `029.png` small-phone: Settings › Calls and dialpad › Hide dialpad numbers (switched)
  - Hide dialpad numbers: switched, then back
- `030.png` small-phone: Settings › Calls and dialpad › Vibrate on key press (switched)
  - Vibrate on key press: switched, then back
- `031.png` small-phone: Settings › Calls and dialpad › Key tones (switched)
  - Key tones: switched, then back
- `032.png` small-phone: Settings › Accounts
  - Accounts: opened Accounts
- `033.png` small-phone: Settings › Accounts › This phone, 0 shown (over the page)
  - This phone, 0 shown: changed the page
- `034.png` small-phone: Settings › Accounts › This phone, Hidden (over the page)
  - This phone, Hidden: changed the page
- `035.png` small-phone: Settings › Accounts › New contacts go to, This phone (over the page)
  - New contacts go to, This phone: opened a dialog
- `036.png` small-phone: Settings › Permissions
  - Permissions: opened Permissions
  - Contacts, Not allowed: opened another app or Android's own screen
  - Phone, Not allowed: opened another app or Android's own screen
  - Notifications, Allowed: opened another app or Android's own screen
  - Nearby devices, Not allowed: opened another app or Android's own screen
  - App permissions: opened another app or Android's own screen
  - Back from Speed dial: Speed dial › Calls and dialpad › Settings › Calls, then out of the app

# Coverage

21 top-level Settings rows, walked by 4 shards:

- Plenty Connect: shard 1
- Other ways to sync: shard none
- Your data: shard none
- Backups: shard none
- Recycle bin: shard none
- Tabs: shard none
- Calls and dialpad: shard 1
- Voicemail: shard none
- Contact list: shard none
- Blocking and scams: shard none
- Accounts: shard 1
- Notifications: shard none
- Permissions: shard 1
- Make it yours: shard none
- Accessibility: shard none
- Language and region: shard none
- Format: shard none
- Privacy and security: shard none
- Help: shard none
- About: shard none
- Plenty Software: shard none

Every page walked (6): rows seen, walked, left on purpose:

- small-phone: Settings: 6 seen, 4 walked, 2 left
- small-phone: Settings › Plenty Connect: 2 seen, 1 walked, 1 left
- small-phone: Settings › Calls and dialpad: 14 seen, 11 walked, 3 left
- small-phone: Settings › Calls and dialpad › Speed dial: 10 seen, 9 walked, 1 left
- small-phone: Settings › Accounts: 4 seen, 3 walked, 1 left
- small-phone: Settings › Permissions: 7 seen, 5 walked, 2 left
