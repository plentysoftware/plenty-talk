# Fresh-install restore check

- roles before: {'android.app.role.DIALER': 'com.google.android.dialer', 'android.app.role.SMS': 'com.google.android.apps.messaging'}
- sent: 7 records in contacts, calls, texts
- tapped Join
- before the roles: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
- gave 2 roles and 10 permissions
- after the roles (187 s): contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
- after another round: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
- first open again: data cleared, roles back with {'android.app.role.DIALER': 'com.google.android.dialer', 'android.app.role.SMS': 'com.google.android.apps.messaging'}
- default-app step: tapped 'Make it my phone and texting\xa0app'
- Android's questions on first open: ['Set Plenty Talk as your default phone app?', 'Set Plenty Talk as your default SMS app?']
- after the default-app step, held: {'android.app.role.DIALER': True, 'android.app.role.SMS': True}

## Problems

- the joined screen didn't say what's waiting within 3 minutes of the join
- Settings › Plenty Connect didn't say what's waiting after Got it
- not everything came in once within 180 s: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
- after another round, not each once: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
listening http://127.0.0.1:18990
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
```
