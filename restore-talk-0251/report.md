# Fresh-install restore check

- roles before: {'android.app.role.DIALER': 'com.google.android.dialer', 'android.app.role.SMS': 'com.google.android.apps.messaging'}
- sent: 7 records in contacts, calls, texts
- before the roles: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
- gave 2 roles and 10 permissions
- after the roles (182 s): contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
- after another round: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
- first open again: data cleared, roles back with {'android.app.role.DIALER': 'com.google.android.dialer', 'android.app.role.SMS': 'com.google.android.apps.messaging'}
- Android's questions on first open: []
- after the default-app step, held: {'android.app.role.DIALER': False, 'android.app.role.SMS': False}

## Problems

- the join link didn't show a Join button
- not everything came in once within 180 s: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
- after another round, not each once: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
- first open didn't show Start fresh
- first open asked Android 0 of the 2 roles' questions: []
- after answering yes to every question, roles held: {'android.app.role.DIALER': False, 'android.app.role.SMS': False}

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
listening http://127.0.0.1:18990
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
```
