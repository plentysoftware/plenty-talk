# Fresh-install restore check

- roles before: {'android.app.role.DIALER': 'com.google.android.dialer', 'android.app.role.SMS': 'com.google.android.apps.messaging'}
- sent: 7 records in contacts, calls, texts
- tapped Join
- joined screen: 'Joined The Testers. Your data will start syncing now.\n\n2 calls and 3 texts from Plenty Connect are waiting. Make Plenty Talk your phone and texting app to bring them in.'
- tapped Got it
- tapped Not now on the roles step
- Settings › Plenty Connect: 'Waiting for you. The Testers · as Alex\nThis phone: Google sdk_gphone64_x86_64\nLast sync: just now\n2 calls and 3 texts from Plenty Connect are waiting. Make Plenty Talk your phone and texting app to bring them in.'
- before the roles: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
- gave 2 roles and 10 permissions
- after the roles (186 s): contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×1, 0400700202@1797760800000×1; texts Restore check: are you home?×1, Restore check: back at six×1, Restore check: ladder please×1
- after another round: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×1, 0400700202@1797760800000×1; texts Restore check: are you home?×1, Restore check: back at six×1, Restore check: ladder please×1
- first open again: data cleared, roles back with {'android.app.role.DIALER': 'com.google.android.dialer', 'android.app.role.SMS': 'com.google.android.apps.messaging'}
- default-app step: tapped 'Make it my phone and texting\xa0app'
- Android's questions on first open: ['Set Plenty Talk as your default phone app?', 'Set Plenty Talk as your default SMS app?']
- after the default-app step, held: {'android.app.role.DIALER': True, 'android.app.role.SMS': True}

## Problems

- not everything came in once within 180 s: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×1, 0400700202@1797760800000×1; texts Restore check: are you home?×1, Restore check: back at six×1, Restore check: ladder please×1
- after another round, not each once: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×1, 0400700202@1797760800000×1; texts Restore check: are you home?×1, Restore check: back at six×1, Restore check: ladder please×1

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
listening http://127.0.0.1:18990
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
```
