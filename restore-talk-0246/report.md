# Fresh-install restore check

- roles before: dialer 'com.google.android.dialer', sms 'com.google.android.apps.messaging'
- tapped Join
- before the roles: contacts {'Mo Restoreby': 0, 'Kit Restoreby': 0}, calls {'0400700201@1797757200000': 0, '0400700202@1797760800000': 0}, texts {'Restore check: are you home?': 0, 'Restore check: back at six': 0, 'Restore check: ladder please': 0}
- gave the phone and texting roles
- after the roles (3 s): contacts {'Mo Restoreby': 1, 'Kit Restoreby': 1}, calls {'0400700201@1797757200000': 1, '0400700202@1797760800000': 1}, texts {'Restore check: are you home?': 1, 'Restore check: back at six': 1, 'Restore check: ladder please': 1}, pins {'Mo Restoreby': ['1'], 'Kit Restoreby': ['0']}
- after another round: contacts {'Mo Restoreby': 1, 'Kit Restoreby': 1}, calls {'0400700201@1797757200000': 1, '0400700202@1797760800000': 1}, texts {'Restore check: are you home?': 1, 'Restore check: back at six': 1, 'Restore check: ladder please': 1}, pins {'Mo Restoreby': ['1'], 'Kit Restoreby': ['0']}

## Problems

- no waiting words within 4 minutes of the join (no roles held)

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
listening http://127.0.0.1:18990
plenty-connect: not set up yet. Open the web page and use this setup code: ABCD-EFGH-IJKL
```
