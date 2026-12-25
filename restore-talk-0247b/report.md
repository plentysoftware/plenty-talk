# Fresh-install restore check

- roles before: dialer 'com.google.android.dialer', sms 'com.google.android.apps.messaging'
- tapped Join
- joined screen: 'Joined The Testers. Your data will start syncing now.\n\n2 contacts, 2 calls and 3 texts from Plenty Connect are waiting. Make Plenty Talk your phone and texting app to bring them in.'
- tapped Got it
- tapped Not now on the roles step
- Settings › Plenty Connect: 'Waiting for you. The Testers · as Alex\nThis phone: Google sdk_gphone64_x86_64\nLast sync: just now\n2 contacts, 2 calls and 3 texts from Plenty Connect are waiting. Make Plenty Talk your phone and texting app to bring them in.'
- before the roles: contacts {'Mo Restoreby': 0, 'Kit Restoreby': 0}, calls {'0400700201@1797757200000': 0, '0400700202@1797760800000': 0}, texts {'Restore check: are you home?': 0, 'Restore check: back at six': 0, 'Restore check: ladder please': 0}
- gave the phone and texting roles
- after the roles (6 s): contacts {'Mo Restoreby': 1, 'Kit Restoreby': 1}, calls {'0400700201@1797757200000': 1, '0400700202@1797760800000': 1}, texts {'Restore check: are you home?': 1, 'Restore check: back at six': 1, 'Restore check: ladder please': 1}, pins {'Mo Restoreby': ['1'], 'Kit Restoreby': ['0']}
- after another round: contacts {'Mo Restoreby': 1, 'Kit Restoreby': 1}, calls {'0400700201@1797757200000': 1, '0400700202@1797760800000': 1}, texts {'Restore check: are you home?': 1, 'Restore check: back at six': 1, 'Restore check: ladder please': 1}, pins {'Mo Restoreby': ['1'], 'Kit Restoreby': ['0']}
- first open again: data cleared, roles back with 'com.google.android.dialer' and 'com.google.android.apps.messaging'
- default-app step: tapped 'Make it my phone and texting app'
- Android's questions on first open: ['Set Plenty Talk as your default phone app?', 'Set Plenty Talk as your default SMS app?']
- after the default-app step: phone role held, texting role held
- Messages before the new text: ['Kit, Unread: Restore check: ladder please', 'Mo: Restore check: back at six']
- the emulator's phone line sent 'Restore check: a new text' from 0400700201
- Messages after the new text: ['Mo, Unread: Restore check: a new text', 'Kit, Unread: Restore check: ladder please']
- after tapping the row: the conversation, ['Back', 'Mo Restoreby', 'Call', 'Details', 'More options', '0400 700 201', '20 Dec', 'Restore check: are you home?', '9:01 am', 'Restore check: back at six', '9:02 am', 'Today']

## Problems

- after opening the new text's conversation and going back, it wasn't on top: ['Messages', 'Settings', 'Search messages', 'All', 'Unread', 'Read', 'Mo Restoreby', 'Pin', 'Kit, Unread: Restore check: ladder please', 'Mo: Restore check: a new text', 'Start a conversation', 'Calls', 'Messages', 'Contacts', 'Talk']

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
listening http://127.0.0.1:18990
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
```
