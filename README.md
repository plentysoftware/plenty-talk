<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Talk icon">
</p>

<h1 align="center">Plenty Talk</h1>

<p align="center">
  <strong>Calls, texts and contacts in one app.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-talk/releases"><img alt="Beta version" src="https://img.shields.io/github/v/release/plentysoftware/plenty-talk?include_prereleases&label=beta&color=ffcd00"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-0B6E4F">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-talk/releases"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://plentysoftware.org/apps/talk/#install"><img alt="Get it on F-Droid from the Plenty Apps repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://app/%7B%22id%22%3A%22org.plentysoftware.talk%22%2C%22url%22%3A%22https%3A%2F%2Fgithub.com%2Fplentysoftware%2Fplenty-talk%22%2C%22author%22%3A%22Plenty%20Software%22%2C%22name%22%3A%22Plenty%20Talk%22%2C%22additionalSettings%22%3A%22%7B%5C%22apkFilterRegEx%5C%22%3A%20%5C%22%5Eplenty-talk-%5C%22%2C%20%5C%22includePrereleases%5C%22%3A%20true%7D%22%7D"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#making-it-your-default-app">Default app</a> ·
  <a href="#build">Build it</a> ·
  <a href="#help">Help</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="https://plentysoftware.org/apps/talk/">Website</a> ·
  <a href="#part-of-plenty-apps">All Plenty apps</a>
</p>


<p align="center">
  <img src="https://plentysoftware.org/apps/talk/shots/1.webp" width="200" alt="Plenty Talk: main screen">
  <img src="https://plentysoftware.org/apps/talk/shots/2.webp" width="200" alt="Plenty Talk: Messages, tab 2 of 3">
  <img src="https://plentysoftware.org/apps/talk/shots/3.webp" width="200" alt="Plenty Talk: Contacts, tab 3 of 3">
</p>

Plenty Talk puts your calls, texts and contacts together in one private app. Everything stays on your phone, and it can sync with your household's own Plenty Connect server. Rewritten in Rust from 0.21.0: your settings, call notes, private contacts, archived conversations and the recycle bin come across by themselves the first time it opens. 0.22.0 (19 December 2026) was checked on a Pixel 9a as the phone and texting app.

> **Beta.** Plenty Talk is in beta (versions 0.x; the badge above shows the newest). It works and people use it every day, but expect the odd rough edge, and back up anything important. Releases are marked "(beta)".

## What it does

- **Three tabs**: Calls, Messages and Contacts, in a coloured bar at the bottom. Turn off a tab you use another app for.
- **Pinned people**: Up to 8 favourites at the top, one tap to call or text.
- **Needs you**: Missed calls and unread texts you haven't got back to yet, first.
- **Use the app during a call**: Opening Talk during a call no longer jumps to the call screen: a call bar stays at the top with Mute, Speaker and End, and Back to Talk leaves the call running. An incoming call still rings full screen.
- **Calls**: A full dialler, speed dial, call back, hold, merge and swap, blocking, and Silence unknown callers (they still reach voicemail and your history). Filter the history by missed, incoming or outgoing, search it, select calls to delete or clear it all. **Call details** has a note on any call, Text, Add a contact (or add the number to someone you have), Copy, Block, This is a scam and Delete. A missed call shows a notification with Call back and Text. With two SIMs, choose which one calls each number; give anyone their own ringtone.
- **Voicemail**: Call it and, where your carrier sends visual voicemail, play each message or turn it into words on the phone itself (English only, after a one-time download of the speech model, if you say yes). Where your carrier texts you about voicemail and missed calls instead, those texts show in Voicemail too. The wordings Talk knows are in [data/voicemail-wordings.json](data/voicemail-wordings.json): common English wordings, first checked against one Australian carrier's notices; Talk checks that list once a week, so a new wording needs no update. If your carrier's isn't read, tap the text in its conversation and choose **This is a voicemail notice**.
- **Scam checks**: Every incoming call and text is checked on the phone. **Suspicious number** marks the patterns scammers use (one-ring numbers on international networks, a number made to look like your own, a text with a link and scam wording); **Potential scam** marks numbers you've reported with This is a scam. Mark any number Not a scam, and send scam numbers to voicemail if you like (off to start). Your scam reports sync with your other phones through Plenty Connect 0.35.0 and later (private to you); on an older server they stay on the phone (and go to your paired phone). There is no downloaded scam list: no free list covers Australian numbers, so that download is off.
- **Messages**: Texts and picture messages, search, conversations pinned to the top, tap a text to copy, forward or delete it, archive, the recycle bin, quick replies (in the conversation and on the notification), a Copy button for one-time codes (and an option to tidy them away after a day), reactions from iPhones and Google Messages shown on the right message, blocked words, and picture messages as big as your carrier allows. **Scheduled texts** (the clock beside Send) send themselves at the day and time you pick; mute a conversation for 1 to 24 hours or until you turn it back on; give a person or a whole contact group their own message sound.
- **Contacts**: Every account in one list (this phone, DAVx⁵, Google and more; choose which show and where new contacts go), Favourites and your groups as chips, private contacts, every call and text with someone in one timeline, a colour for each person that shows round their photo, in their texts and when they call, **emergency contacts** with a red ✱ (and a shortcut to your phone's own emergency information), **Find duplicates** to merge copies of one person, birthdays in Plenty Calendar, sharing a contact by QR code, and the household's **Family** group: with Plenty Connect, the contacts your household shares (and contact groups people share with you) are kept as private contacts, and a change you make goes back to everyone where you're allowed to edit.
- **Recycle bin**: Deleted contacts, calls and texts wait 30 days, in one bin shared with Plenty Phone, Messages and Contacts.
- **Plenty Connect**: sync and back up with your household's own server, over an encrypted link. Join Plenty Connect asks first whether to use the Plenty Connect another Plenty app on the phone already uses (one tap), otherwise scan its QR code or paste the join link on the same page. Syncs every 15 minutes (or as often as you pick) and a few seconds after you change something. Choose what this app sends: contacts, call history and texts each on or off.
- **Sync with your other phone**: Pair two phones by QR code (the six digits checked on both) and your contacts, call history (with call notes) and texts stay the same on both, over your own Wi-Fi, encrypted. Or sync through a folder. Calls and texts sync while Talk is your phone and texting app, because Android only lets that app write them.
- **Backups**: Daily or weekly, keeping as many as you choose, and locked with a password if you like.
- **Your data**: choose what to export or import, with a tick box for each part (your settings too), or move everything to a new phone by QR code over Wi-Fi.
- **Make it yours** and **Accessibility**: its own colours or the Plenty Apps family colours, any colour from a wheel, corners, spacing, date format, light, dark or true black, text size, contrast and more.
- **App lock and Hide from screenshots**: lock the app with a PIN, pattern or fingerprint (a call can always be answered), and keep its screens out of screenshots and the recent apps.
- **Send feedback**: email Plenty Software (no account needed) or report it on GitHub; the app and phone details go in only if you tick them.

### Making it your default app

On Android 15 and newer, apps that didn't come from a big app store need one extra step: Settings → Apps → Plenty Talk → ⋮ (top right) → **Allow restricted settings**. Then choose it under Settings → Apps → Default apps.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add the Plenty Apps repo: on your phone, open [https://plentysoftware.org/apps/talk/](https://plentysoftware.org/apps/talk/) and tap **Add the Plenty Apps repo**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Plenty Talk. |
| **Obtainium** | [Add Plenty Talk to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://app/%7B%22id%22%3A%22org.plentysoftware.talk%22%2C%22url%22%3A%22https%3A%2F%2Fgithub.com%2Fplentysoftware%2Fplenty-talk%22%2C%22author%22%3A%22Plenty%20Software%22%2C%22name%22%3A%22Plenty%20Talk%22%2C%22additionalSettings%22%3A%22%7B%5C%22apkFilterRegEx%5C%22%3A%20%5C%22%5Eplenty-talk-%5C%22%2C%20%5C%22includePrereleases%5C%22%3A%20true%7D%22%7D), or add `https://github.com/plentysoftware/plenty-talk`. |
| **APK** | Download it from [Releases](https://github.com/plentysoftware/plenty-talk/releases). |

```
https://apps.plentysoftware.org/repo?fingerprint=DA44D65827E471D60B6237021C0DF362D208F990466E1C71A360FDCD469E2A87
```

Every Plenty app is signed with the same key, so all three give you exactly the same app. To check you have the
real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `DA:44:D6:58:27:E4:71:D6:0B:62:37:02:1C:0D:F3:62:D2:08:F9:90:46:6E:1C:71:A3:60:FD:CD:46:9E:2A:87`

## Help

### Plenty Talk

<details>
<summary><b>Talk, or Phone, Messages and Contacts: which should I install?</b></summary>

Either. Plenty Talk has calls, texts and contacts in one app. Plenty Phone, Messages and Contacts are the same app split three ways, if you'd rather keep them apart. They're built from the same code, share private contacts and the recycle bin, and you can mix them (say Talk for calls and texts, plus Contacts).

</details>

<details>
<summary><b>How do I make it my phone or texting app?</b></summary>

The app asks the first time you open it. To change it later: **Settings › Apps › Default apps** on your phone, then **Phone app** and **SMS app**. If Android won't let you pick it, allow restricted settings first (see "Android blocks a setting" above). Only one app can be the default for each.

</details>

<details>
<summary><b>Do emergency calls work?</b></summary>

Android always makes emergency calls through your phone's own built-in phone app, so keep that installed and enabled (you don't need to use it). Plenty Talk and Plenty Phone hand emergency numbers to it.

</details>

<details>
<summary><b>Incoming calls ring, but the screen doesn't turn on</b></summary>

Allow the app to show over other apps and to show full-screen notifications (it asks; or **Settings › Apps ›** the app). Some brands also need battery use set to **Unrestricted**. There's an **Incoming calls full screen** switch in **Settings › Calls and dialpad**.

</details>

<details>
<summary><b>Some contacts are missing</b></summary>

Check which accounts are shown (**Settings › Accounts**) and whether **Only contacts with numbers** is on (**Settings › Contacts**). Contacts in accounts the app can't see (some work profiles) won't appear.

</details>

<details>
<summary><b>Group texts arrive as separate messages</b></summary>

Turn on **Send group texts as picture messages** in **Settings › Messages**: replies then stay in one conversation (your carrier may charge for MMS).

</details>

<details>
<summary><b>Picture messages won't send or arrive</b></summary>

Picture messages (MMS) need mobile data, even on Wi-Fi. Check mobile data is on and, if your carrier needs it, the APN settings. If the other person doesn't get them, turn off **As big as my carrier allows** in **Settings › Messages**: carriers limit MMS size.

</details>

<details>
<summary><b>How do I block someone?</b></summary>

Add numbers (or bring in a list of them) and blocked words in **Settings › Blocking**, with switches for numbers not in your contacts and hidden numbers. **Silence unknown callers** sends them quietly to voicemail instead.

</details>

<details>
<summary><b>Can I use the app during a call?</b></summary>

Yes. Opening Talk, Phone, Messages or Contacts while you're on a call opens the app as usual, with a call bar at the top (Mute, Speaker and End; tap it for the full call screen). **Back to Talk** on the call screen leaves the call running.

</details>

<details>
<summary><b>Do my texts and calls go to my server?</b></summary>

Only if you join Plenty Connect. Then your contacts, call history and texts are kept on your own server (only you can see your calls and texts), so a new phone has them all. Nothing goes anywhere else.

</details>

<details>
<summary><b>Why no RCS?</b></summary>

RCS is the "chat" kind of texting that Google Messages and the iPhone use, with typing dots, read receipts and full-quality photos. Talk sends and receives ordinary texts and picture messages (SMS and MMS), and we'd like it to do RCS too. Today there's no good way for an app like Talk to do it.

- **The rules are open, the door isn't.** Anyone can read the RCS standard (the GSMA's Universal Profile). But to send RCS, an app has to be let in by the carrier's RCS server or Google's (called Jibe, which most carriers use). They only let in Google Messages, Samsung's apps, the iPhone and carriers' own apps.
- **Android keeps RCS for preinstalled apps.** Android's RCS parts are only for apps that come with the phone and are certified by the carrier. An app installed from F-Droid can't use them.
- **Google checks the phone.** Google's RCS checks the phone through Google Play services. Phones without Google, or with a custom Android, have had RCS messages silently dropped.
- **We won't go through Google Messages.** Sending your texts through another company's app, or copying its checks, would go against Talk's privacy promise and break often.

**What we do instead:** people who use Google Messages or an iPhone still get your texts from Talk, as SMS and MMS. Later, **Plenty chat** will let Plenty users text each other through their household's own Plenty Connect server, with typing, receipts, reactions and full-quality photos, and fall back to SMS and MMS for everyone else. That's how iMessage works, and it needs no Google.

**We're watching.** If RCS opens up to apps like Talk (GrapheneOS is building its own RCS, the likeliest way in), we'll add it.

**Read more:**
- Android's own documents on RCS for apps (preinstalled and carrier-certified only): https://source.android.com/docs/core/connect/ims-single-registration
- The GSMA's RCS Universal Profile: https://www.gsma.com/solutions-and-impact/technologies/networks/rcs%20/universal-profile/
- RCS blocked on phones without Google's checks (Android Authority): https://www.androidauthority.com/messages-rcs-custom-rom-3583089/
- GrapheneOS's RCS work (Privacy Guides, November 2026): https://www.privacyguides.org/news/2026/11/21/grapheneos-made-a-proof-of-concept-rcs-messaging-app/

</details>

### Every Plenty app

The same in every app, so you only learn it once. Also on [the help page](https://plentysoftware.org/apps/help/).

**Getting started**

<details>
<summary><b>Is it really free? What's the catch?</b></summary>

There isn't one. Every Plenty app is free and open source (GPL-3.0): no ads, no account, no analytics, no tracking and nothing to pay for. The code is all on GitHub for anyone to read and check.

</details>

<details>
<summary><b>Do I need a server or an account?</b></summary>

No. Every app works fully on its own phone, offline. **Plenty Connect** is an optional server you can run at home so your phones and your household stay in step and backed up. Two phones of your own can also stay in step with no server at all (**Settings › Plenty Connect › Other ways to sync**). Nobody needs an account anywhere.

</details>

<details>
<summary><b>Which Android do I need?</b></summary>

Android 8 or newer, on any phone or tablet. No Google Play services needed, so they run on GrapheneOS, CalyxOS, /e/OS and LineageOS too.

</details>

<details>
<summary><b>How do I get updates?</b></summary>

If you installed from the [Plenty F-Droid repo](https://plentysoftware.org/apps/#install), F-Droid updates them for you. If you installed by hand from GitHub, download the newest APK from the app's releases and open it: it installs over the old one and keeps everything.

</details>

<details>
<summary><b>Why is it called "beta"?</b></summary>

Versions starting with 0 (like 0.20.0) are beta releases: they work, and people use them every day, but expect the odd rough edge and keep a backup of anything important. Version 1.0 means the app is finished and checked on real phones.

</details>

<details>
<summary><b>Android says the app is from an unknown source, or blocks a setting</b></summary>

That's normal for apps not from the Play Store. Allow your app store (or browser) to install apps when Android asks. On Android 13 and newer, some settings (like being the default phone app, or reading notifications) are blocked for side-loaded apps until you allow them: open **Settings › Apps ›** the app, tap the three dots at the top right, then **Allow restricted settings**, and confirm with your screen lock.

</details>

<details>
<summary><b>I had the apps before December 2026, and now there are two of each</b></summary>

The apps moved to Plenty Software, so each one has a new app ID (`org.plentysoftware.…`; it was `family.plenty.…`) and Android treats it as a new app. Install the new one, bring your things across (join Plenty Connect again, or **Move your data** in the old app and bring it in on the new one), check everything is there, then uninstall the old one. If you used the F-Droid repo, remove the old repo and add the new one: the fingerprint is the same.

</details>

**Your data**

<details>
<summary><b>Where is my data kept? Is any of it sent anywhere?</b></summary>

On your phone. It only leaves when you send it: to your own Plenty Connect server, your other phone if you pair them, an account you added (like Nextcloud or Jellyfin), or a person you share with. There is no analytics, crash reporting or advertising ID in any Plenty app.

</details>

<details>
<summary><b>How do I back up?</b></summary>

Open **Settings › Your data › Choose what to export**: tick what goes in (your data, your settings, your Plenty Connect details) and save one file, locked with a password if you like. Keep it somewhere safe, like a USB stick or a cloud folder. **Settings › Backups** makes automatic backups to a folder you pick. With Plenty Connect, your things are on your server too, and the server backs itself up every night.

</details>

<details>
<summary><b>How do I move to a new phone?</b></summary>

**With Plenty Connect:** install the apps on the new phone and join (scan the QR code in the Plenty Connect app and tap **Join all my apps**, or answer **Use Plenty Connect?** when an app starts for the first time). Everything of yours comes straight down.

**Without a server:** on the old phone, open **Settings › Your data › Move to a new phone**, and follow the steps on both phones. Both phones need the same Wi-Fi (or one phone's hotspot). It's encrypted and goes straight from phone to phone. Or save a file with **Choose what to export** on the old phone and bring it in with **Choose what to import** on the new one.

</details>

<details>
<summary><b>Can my two phones stay the same without a server?</b></summary>

Yes. In **Settings › Plenty Connect › Other ways to sync**, choose **Sync with your other phone** on both phones and scan the code one shows with the other (check both show the same six numbers). After that they stay in step whenever they're on the same Wi-Fi, encrypted from phone to phone. The last change wins, and something deleted on one phone goes to the other's recycle bin. **Sync through a folder** does the same through a folder both phones can see (a USB stick, Syncthing, a cloud folder), locked with a password. Each app's page says what it keeps in step.

</details>

<details>
<summary><b>Does bringing something in replace what I have?</b></summary>

No. Bringing things in always adds: anything with the same name is kept twice rather than written over, and nothing you have is removed. With **Choose what to import**, you tick exactly what comes back.

</details>

<details>
<summary><b>I deleted something by mistake</b></summary>

Look in **Settings › Recycle bin** (some apps have it in their menu too): deleted things wait there for 30 days. With Plenty Connect, an admin can also put back anything deleted in the last 30 days from **Recently deleted** on the server's web page or in the Plenty Connect app, and it comes back on every phone it was on.

</details>

<details>
<summary><b>What does the backup password do? I forgot it.</b></summary>

It locks every automatic backup (in **Settings › Backups**), so a copied backup is no use to anyone else. It's kept sealed by your phone's secure hardware. If you forget it, backups made with it can't be opened: nobody (us included) can get it back. Set a new one and make a fresh backup straight away.

</details>

**Plenty Connect (optional)**

<details>
<summary><b>How do I join my household's server?</b></summary>

Easiest: install the **Plenty Connect** app, scan the QR code from the server's web page (**Add a device**), then tap **Join all my apps**. Every Plenty app on the phone joins as you. Apps installed later ask **Use Plenty Connect?** when they start, or say **Welcome back**: one tap and they're in. You can also join one app on its own from its **Settings › Plenty Connect › Scan the QR code**.

</details>

<details>
<summary><b>How do I share something with my family?</b></summary>

Join Plenty Connect first. Then open the list, calendar, note, card or recipe and tap **Share** (**Who sees it**), and choose **Shared with family**: **Everyone in the household** or the people you pick, each able to edit or view only. (**On your account** keeps it to yourself on all your phones; **This phone only** keeps it off the server altogether.) You stay the owner: only you can change who it's shared with, or delete it. Taking a share away takes it off their phones. Without a server, **Share with someone** sends one thing to a phone nearby with a QR code, or through any app.

</details>

<details>
<summary><b>Something shared with me says "View only"</b></summary>

Whoever shared it chose view only. Ask them to change you to **Can edit**.

</details>

<details>
<summary><b>How do I stop syncing, or leave the server?</b></summary>

In the app's **Settings › Plenty Connect**: **Disconnect this app** stops only that app (your data stays on the server). **Leave the server** takes you off on every phone: choose to keep your data on the server, or have it deleted in 30 days. What's on your phones stays on your phones either way.

</details>

<details>
<summary><b>An app asks me to join again</b></summary>

From version 0.20.0 the link between phone and server must be encrypted, and phones that joined before Plenty Connect 0.2.0 can't do that. Scan a new code (the server's **Add a device**, or **Join all my apps** in the Plenty Connect app) and everything carries on: nothing on the phone or the server is lost.

</details>

<details>
<summary><b>Is it safe? Who can see my things on the server?</b></summary>

Only you, and the people you share with. The link between phone and server is encrypted (even at home), the data is encrypted on the server's disk, and each app signs every request with its own key. Admins run the server, but each person has their own space.

</details>

<details>
<summary><b>Where do I find the full guide?</b></summary>

The [Plenty Connect guide](https://github.com/plentysoftware/plenty-connect/blob/main/docs/guide.md) covers setting the server up, people and admins, passphrases, phones, sharing, backups, updates, Home Assistant and getting to it away from home.

</details>

**Settings and privacy**

<details>
<summary><b>Every app's settings are in the same order</b></summary>

On purpose: **Plenty Connect** (with **Other ways to sync**), **Your data**, **Backups** and the **Recycle bin**, then the app's own settings, **Notifications**, **Permissions**, **Make it yours**, **Accessibility**, **Language and region**, **Format**, **Privacy and security**, and **Help**, **Send feedback** and **About**. An app with real technical settings has **Advanced** just before Help; rows an app has nothing for aren't there (Plenty Calculator has no Plenty Connect). **Search settings** at the top finds any setting.

</details>

<details>
<summary><b>How do I lock the app?</b></summary>

Open **Settings › Privacy and security › App lock** and choose fingerprint or face, a PIN or a pattern, and how long it stays unlocked after you leave it. The PIN and pattern are kept on the phone as a salted hash. Turn on **Hide from screenshots** there too: it also blanks the app's preview in your recent apps.

</details>

<details>
<summary><b>What does the Permissions page show?</b></summary>

**Settings › Permissions** lists every permission the app uses, what it's for in plain words and whether it's allowed. Tap one to allow it, or to open Android's page for it. **App permissions** at the bottom opens all of them in Android's settings.

</details>

<details>
<summary><b>Where are units, dates and the 12 or 24-hour clock?</b></summary>

**Settings › Format**: units and measurements, currency, how dates are written, 12 or 24-hour time and the first day of the week. Each starts from your region (**Settings › Language and region**), and you can change any of them. They're the same setting in every Plenty app.

</details>

<details>
<summary><b>Can I copy my look and settings to another app or phone?</b></summary>

Yes: **Settings › Your data › Choose what to export**, tick only **Settings**, then bring the file in on the other phone with **Choose what to import**. It holds settings only (colours, layout, accessibility), never your data or anything secret. **Reset all settings** (**Your data › On this phone**) puts every setting back without touching your data or app lock.

</details>

<details>
<summary><b>Reminders or notifications come late, or not at all</b></summary>

Some phones close apps in the background to save battery. In the app's **Settings › Permissions**, allow notifications and **Alarms and reminders** if it lists them, and set battery use to **Unrestricted**. [dontkillmyapp.com](https://dontkillmyapp.com/) has steps for each phone brand.

</details>

**Problems and ideas**

<details>
<summary><b>The app closed unexpectedly</b></summary>

Sorry about that. The next time you open it, it says so and offers **Copy details**. Those details stay on your phone: nothing is sent anywhere. Paste them into **Settings › Send feedback** (email Plenty Software, or report it on GitHub) and we'll fix it.

</details>

<details>
<summary><b>How do I report a problem or suggest something?</b></summary>

**Settings › Send feedback**: **Email Plenty Software** (no account needed; tick the box to add the app and Android versions and the phone's model, and it shows exactly what goes in), or **Report on GitHub** (needs a GitHub account; everyone can see it). Or email [support@plentysoftware.org](mailto:support@plentysoftware.org) yourself. Security problems: please follow the app's **SECURITY.md** instead of a public issue.

</details>

<details>
<summary><b>Can I help?</b></summary>

Yes: report bugs, suggest ideas, or send a pull request. Every app builds with Android Studio from its GitHub repo (see **Build** on its page).

</details>

Still stuck? [Open an issue](https://github.com/plentysoftware/plenty-talk/issues/new) or email [support@plentysoftware.org](mailto:support@plentysoftware.org).

## Build

Plenty Talk is written in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core) (its screens in
[Slint](https://slint.dev)). GitHub Actions builds every APK (`.github/workflows/build.yml`); to build one yourself:

```
git clone --recurse-submodules https://github.com/plentysoftware/plenty-talk
cd plenty-talk
cargo test --workspace
(cd crates/app && GGML_NATIVE=OFF GGML_CPU_ARM_ARCH=armv8.2-a+dotprod+fp16 cargo ndk --platform 26 -t arm64-v8a -o jniLibs build --release)
./gradlew -p android assembleDebug
```

One Rust library serves all four apps; `assembleDebug` makes Talk, Phone, Messages and Contacts (product flavours `talk`, `phone`, `messages`, `contacts`). whisper.cpp (for voicemail's Turn into words) is built from source by `cargo ndk` with the Android NDK, CMake and clang; the 32-bit and x86_64 builds go through `plenty-core/tools/android-bindgen.sh`.

## Credits

With thanks to [Fossify Phone](https://github.com/FossifyOrg/Phone), [Fossify Messages](https://github.com/FossifyOrg/Messages) and [Fossify Contacts](https://github.com/FossifyOrg/Contacts), and everyone who worked on them.

- [whisper.cpp](https://github.com/ggml-org/whisper.cpp) (MIT), through [whisper-rs](https://codeberg.org/tazz4843/whisper-rs) (Unlicense): voicemail turned into words on the phone.
- [FUTO's Whisper models](https://keyboard.futo.tech/voice-input-models) (Apache-2.0, fine-tuned from OpenAI's Whisper): English-74, downloaded from FUTO only if you say yes. None comes with the app.
- [SQLite](https://sqlite.org) (public domain) through [rusqlite](https://github.com/rusqlite/rusqlite) (MIT): reading 0.20.4's data once, when it updates. [zip](https://github.com/zip-rs/zip2) (MIT): backups.
- [Plenty Core](https://github.com/plentysoftware/plenty-core) (GPL-3.0) and [Slint](https://slint.dev) (GPL-3.0): the app's base and its screens.

Every library it uses, with its licence: [the credits page](https://plentysoftware.org/apps/credits/).

## Privacy

No ads, no account, no analytics, no tracking. Your calls, texts and contacts stay on your phone unless you join your own Plenty Connect server or pair your other phone. Scam checks happen on the phone, and numbers are never sent anywhere for them; there is no scam list download. Apart from your own server, the app goes online in two places only: FUTO (keyboard.futo.org), once, for the voicemail speech model, and only if you say yes; and GitHub (raw.githubusercontent.com), once a week, for Plenty's list of the carriers' voicemail wordings (nothing about you is sent). Texts and picture messages go through your carrier, as every texting app's do.

## Part of Plenty Apps

<p align="center"><a href="https://plentysoftware.org/apps/"><img src="https://plentysoftware.org/apps/brand/plenty-apps-logo.svg" width="300" alt="Plenty Apps"></a></p>

<p align="center">A family of free, open-source, local-first Android apps. Private by design, open for anyone to
check, and built to keep working for years without anyone's cloud.</p>

<p align="center"><a href="https://plentysoftware.org/apps/phone/"><img src="https://plentysoftware.org/apps/brand/icons/phone.svg" width="52" alt="Plenty Phone" title="Plenty Phone"></a> <a href="https://plentysoftware.org/apps/messages/"><img src="https://plentysoftware.org/apps/brand/icons/messages.svg" width="52" alt="Plenty Messages" title="Plenty Messages"></a> <a href="https://plentysoftware.org/apps/contacts/"><img src="https://plentysoftware.org/apps/brand/icons/contacts.svg" width="52" alt="Plenty Contacts" title="Plenty Contacts"></a> <a href="https://plentysoftware.org/apps/calendar/"><img src="https://plentysoftware.org/apps/brand/icons/calendar.svg" width="52" alt="Plenty Calendar" title="Plenty Calendar"></a> <a href="https://plentysoftware.org/apps/notes/"><img src="https://plentysoftware.org/apps/brand/icons/notes.svg" width="52" alt="Plenty Notes" title="Plenty Notes"></a> <a href="https://plentysoftware.org/apps/to-do/"><img src="https://plentysoftware.org/apps/brand/icons/to-do.svg" width="52" alt="Plenty To Do" title="Plenty To Do"></a> <a href="https://plentysoftware.org/apps/clock/"><img src="https://plentysoftware.org/apps/brand/icons/clock.svg" width="52" alt="Plenty Clock" title="Plenty Clock"></a> <a href="https://plentysoftware.org/apps/calculator/"><img src="https://plentysoftware.org/apps/brand/icons/calculator.svg" width="52" alt="Plenty Calculator" title="Plenty Calculator"></a> <a href="https://plentysoftware.org/apps/voice-recorder/"><img src="https://plentysoftware.org/apps/brand/icons/voice-recorder.svg" width="52" alt="Plenty Voice Recorder" title="Plenty Voice Recorder"></a> <a href="https://plentysoftware.org/apps/wallet/"><img src="https://plentysoftware.org/apps/brand/icons/wallet.svg" width="52" alt="Plenty Wallet" title="Plenty Wallet"></a> <a href="https://plentysoftware.org/apps/music/"><img src="https://plentysoftware.org/apps/brand/icons/music.svg" width="52" alt="Plenty Music" title="Plenty Music"></a> <a href="https://plentysoftware.org/apps/recipes/"><img src="https://plentysoftware.org/apps/brand/icons/recipes.svg" width="52" alt="Plenty Recipes" title="Plenty Recipes"></a> <a href="https://plentysoftware.org/apps/files/"><img src="https://plentysoftware.org/apps/brand/icons/files.svg" width="52" alt="Plenty Files" title="Plenty Files"></a> <a href="https://plentysoftware.org/apps/weather/"><img src="https://plentysoftware.org/apps/brand/icons/weather.svg" width="52" alt="Plenty Weather" title="Plenty Weather"></a> <a href="https://plentysoftware.org/apps/warranty/"><img src="https://plentysoftware.org/apps/brand/icons/warranty.svg" width="52" alt="Plenty Warranty" title="Plenty Warranty"></a> <a href="https://plentysoftware.org/apps/gallery/"><img src="https://plentysoftware.org/apps/brand/icons/gallery.svg" width="52" alt="Plenty Gallery" title="Plenty Gallery"></a> <a href="https://plentysoftware.org/apps/mail/"><img src="https://plentysoftware.org/apps/brand/icons/mail.svg" width="52" alt="Plenty Mail" title="Plenty Mail"></a> <a href="https://plentysoftware.org/apps/maps/"><img src="https://plentysoftware.org/apps/brand/icons/maps.svg" width="52" alt="Plenty Maps" title="Plenty Maps"></a> <a href="https://plentysoftware.org/apps/plants/"><img src="https://plentysoftware.org/apps/brand/icons/plants.svg" width="52" alt="Plenty Plants" title="Plenty Plants"></a> <a href="https://plentysoftware.org/apps/camera/"><img src="https://plentysoftware.org/apps/brand/icons/camera.svg" width="52" alt="Plenty Camera" title="Plenty Camera"></a> <a href="https://plentysoftware.org/apps/budget/"><img src="https://plentysoftware.org/apps/brand/icons/budget.svg" width="52" alt="Plenty Budget" title="Plenty Budget"></a> <a href="https://plentysoftware.org/apps/bookmarks/"><img src="https://plentysoftware.org/apps/brand/icons/bookmarks.svg" width="52" alt="Plenty Bookmarks" title="Plenty Bookmarks"></a> <a href="https://plentysoftware.org/apps/health/"><img src="https://plentysoftware.org/apps/brand/icons/health.svg" width="52" alt="Plenty Health" title="Plenty Health"></a> <a href="https://plentysoftware.org/apps/code-scanner/"><img src="https://plentysoftware.org/apps/brand/icons/code-scanner.svg" width="52" alt="Plenty Code Scanner" title="Plenty Code Scanner"></a> <a href="https://plentysoftware.org/apps/news/"><img src="https://plentysoftware.org/apps/brand/icons/news.svg" width="52" alt="Plenty News" title="Plenty News"></a> <a href="https://plentysoftware.org/apps/connect/"><img src="https://plentysoftware.org/apps/brand/icons/connect.svg" width="52" alt="Plenty Connect" title="Plenty Connect"></a></p>

<p align="center"><a href="https://plentysoftware.org/apps/">See all the apps</a> · <a href="https://github.com/plentysoftware/plenty-apps">The shared code</a></p>

## Licence

GPL-3.0. See [LICENSE](LICENSE).
