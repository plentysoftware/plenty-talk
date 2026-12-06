# Household check: org.plentysoftware.contacts

## Problems

None found.
Screen: normal, 1080x2400


## Plenty Connect app first


![Plenty Connect app: joined](shots/001-plenty-connect-app-joined.png)  
Plenty Connect app: joined

- the Plenty Connect app joined the test household


## light


![light: first open 1](shots/002-light-first-open-1.png)  
light: first open 1

![light: first open 2](shots/003-light-first-open-2.png)  
light: first open 2

![light: first open 3](shots/004-light-first-open-3.png)  
light: first open 3

![light: main screen](shots/005-light-main-screen.png)  
light: main screen

![light: main screen: Pin](shots/006-light-main-screen-pin.png)  
light: main screen: Pin

- light: main screen: opened Pin

![light: tab New contact](shots/007-light-tab-new-contact.png)  
light: tab New contact

![light: settings](shots/008-light-settings.png)  
light: settings

![Settings > Plenty Connect](shots/009-settings-plenty-connect.png)  
Settings > Plenty Connect

- Settings > Plenty Connect: opened a new screen or dialog

![Settings > Plenty Connect > Sync now](shots/010-settings-plenty-connect-sync-now.png)  
Settings > Plenty Connect > Sync now

- Settings > Plenty Connect > Sync now: opened a new screen or dialog


## Scenarios (checked on the server)


- first install, after the Plenty Connect app: {"devices": [["s1:O3_6_3bC-gVPvZFGViUs3PT9T-pxm0ZlZuTdSIt45MPMCXAYbg", "dev_ZkJX-72x.", "removed", null], ["s1:-PWxJMjGg5deLM4W3U7UisQZ6vtDNc-9hC4Q0RnQOlEPR-i7rzk", "dev_eZDz--MS.", "on", null], ["s1:rTrYuHp9VWKqls1pJHX_-zOy1oPbt80op93du9TApR1ryr46hAEge_EcJ2AZgrk69y6UpZwg", "dev_yiP2bezl.", "on", null]], "records": {"contacts": {"dev_8FS1ONI8.": 1, "dev_eZDz--MS.": 1, "dev_g_iQFD5i.": 1, "dev_yiP2bezl.": 1}}}

![reinstalled: first open 1](shots/011-reinstalled-first-open-1.png)  
reinstalled: first open 1

![reinstalled: first open 2](shots/012-reinstalled-first-open-2.png)  
reinstalled: first open 2

![reinstalled: first open 3](shots/013-reinstalled-first-open-3.png)  
reinstalled: first open 3

![reinstalled: after Use Plenty Connect](shots/014-reinstalled-after-use-plenty-connect.png)  
reinstalled: after Use Plenty Connect

- uninstalled and installed again: {"devices": [["s1:O3_6_3bC-gVPvZFGViUs3PT9T-pxm0ZlZuTdSIt45MPMCXAYbg", "dev_ZkJX-72x.", "removed", null], ["s1:-PWxJMjGg5deLM4W3U7UisQZ6vtDNc-9hC4Q0RnQOlEPR-i7rzk", "dev_eZDz--MS.", "on", null], ["s1:rTrYuHp9VWKqls1pJHX_-zOy1oPbt80op93du9TApR1ryr46hAEge_EcJ2AZgrk69y6UpZwg", "dev_yiP2bezl.", "removed", "dev_0pFc4hTu4yjY"], ["s1:rTrYuHp9VWKqls1pJHX_-zOy1oPbt80op93du9TApR1ryr46hAEge_EcJ2AZgrk69y6UpZwg", "dev_0pFc4hTu.", "on", null]], "records": {"contacts": {"dev_0pFc4hTu.": 1, "dev_8FS1ONI8.": 1, "dev_eZDz--MS.": 1, "dev_g_iQFD5i.": 1}}}

![reinstalled: main screen](shots/015-reinstalled-main-screen.png)  
reinstalled: main screen

![Plenty Connect page](shots/016-plenty-connect-page.png)  
Plenty Connect page

![left Plenty Connect](shots/017-left-plenty-connect.png)  
left Plenty Connect

![join screen](shots/018-join-screen.png)  
join screen

- left and joined again: {"devices": [["s1:O3_6_3bC-gVPvZFGViUs3PT9T-pxm0ZlZuTdSIt45MPMCXAYbg", "dev_ZkJX-72x.", "removed", null], ["s1:-PWxJMjGg5deLM4W3U7UisQZ6vtDNc-9hC4Q0RnQOlEPR-i7rzk", "dev_eZDz--MS.", "on", null], ["s1:rTrYuHp9VWKqls1pJHX_-zOy1oPbt80op93du9TApR1ryr46hAEge_EcJ2AZgrk69y6UpZwg", "dev_yiP2bezl.", "removed", "dev_0pFc4hTu4yjY"], ["s1:rTrYuHp9VWKqls1pJHX_-zOy1oPbt80op93du9TApR1ryr46hAEge_EcJ2AZgrk69y6UpZwg", "dev_0pFc4hTu.", "on", null]], "records": {"contacts": {"dev_0pFc4hTu.": 1, "dev_8FS1ONI8.": 1, "dev_eZDz--MS.": 1, "dev_g_iQFD5i.": 1}}}
# The test household

- Declan (admin): the app on the emulator joins as him.
- Sam: shares a calendar (Sam's footy), a note (Holiday ideas) and a list (Camping gear) with Declan, can edit;
  keeps a diary note and a text to himself (Declan must not see them).
- The household: Family calendar (with Dinner at Nan's), School terms (a calendar link, from the server),
  Groceries shopping list, a Wi-Fi note (view only), Aunty May (a family contact), a library card in Wallet.
- Declan's old phone (removed from the server): one of each thing for every app, "From your old phone (…)". They must come back.
- Declan's work phone (still on the server): one of each, "From your other phone (…)". They stay that phone's.
- Recordings (with their audio): from the old phone, a plain one, a WAV meeting with a description, transcript and markers, a FLAC
  song idea and a 41 MB WAV lecture (sent in pieces); one from the work phone; and "Sam's voice memo" shared with Declan, view only.
- Recipes: a meal on the plan with each recipe. Warranty: a warranty. Plants: a home with a plant in it. Files: Declan's settings with two clouds, from the old phone.
- Talk: a contact, a call and a text from each phone (and the same for Contacts, Phone and Messages on their own).

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: TEST-HOUS-EHLD
Plenty Connect 0.20.1 on port 8787, data in /tmp/household-cCpOfr
```
