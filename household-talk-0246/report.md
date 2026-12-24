# Screens check: org.plentysoftware.talk.debug

## Problems

- normal: Settings › Your data › Select all: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 025.png)

The app's language: en-AU.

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
- `009.png` normal: Settings › Plenty Connect
  - Plenty Connect: opened Plenty Connect
- `010.png` normal: Settings › Plenty Connect › Sync now (over the page)
  - Sync now: changed the page
- `011.png` normal: Settings › Plenty Connect › Sync in the background, Every 15 minutes (over the page)
  - Sync in the background, Every 15 minutes: opened a dialog
- `012.png` normal: Settings › Plenty Connect › Everything this phone sends to the server and gets back is encrypted with the server's own key, which came in the QR code. Each request is also signed with this phone's key, so no one else can pretend to be it. (over the page)
  - Everything this phone sends to the server and gets back is encrypted with the server's own key, which came in the QR code. Each request is also signed with this phone's key, so no one else can pretend to be it.: changed the page
- `013.png` normal: Settings › Plenty Connect › Contacts (switched)
  - Contacts: switched, then back
- `014.png` normal: Settings › Plenty Connect › Texts (switched)
  - Texts: switched, then back
- `015.png` normal: Settings › Other ways to sync
  - Other ways to sync: opened Other ways to sync
- `016.png` normal: Settings › Other ways to sync › Sync with another device, Off
  - Sync with another device, Off: opened Sync with another device
- `017.png` normal: Settings › Other ways to sync › Sync with another device, Off › Pair a device
  - Pair a device: opened Pair a device
- `018.png` normal: Settings › Other ways to sync › Sync through a folder, Off
  - Sync through a folder, Off: opened Sync through a folder
  - Choose folder, None: opened another app or Android's own screen
- `019.png` normal: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password (over the page)
  - Lock the sync files, With the backup password: opened a dialog
- `020.png` normal: Settings › Your data
  - Your data: opened Your data
- `021.png` normal: Settings › Your data › Choose what to export (over the page)
  - Choose what to export: changed the page
- `022.png` normal: Settings › Your data › Contacts. All 0 (switched)
  - Contacts. All 0: switched, then back
- `023.png` normal: Settings › Your data › Contacts. None (switched)
  - Contacts. None: switched, then back
- `024.png` normal: Settings › Your data › Open Contacts (over the page)
  - Open Contacts: changed the page
  - (Select all did nothing: the list scrolled down, and it's tapped again)
  - Select all: did nothing on screen, twice
  - PROBLEM: normal: Settings › Your data › Select all: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 025.png)

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
listening http://127.0.0.1:18990
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
```
