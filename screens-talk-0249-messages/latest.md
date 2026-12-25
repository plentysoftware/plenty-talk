# screens-talk-0249-messages: failure

- commit: daf3661873235f58e69b363d3901b09e7ec74464
- ref: talk-0249
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51843727619
- pictures: in the run's downloads (14 days)
- time: 2026-12-25T22:12:37Z

## Errors
```
PROBLEM: normal: normal: Settings › Your data › Transfer between devices › Send to a device nearby (over the page): Send to a device nearby: its last line is one word alone ('nearby'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 015.png)
walk: normal: Settings › Your data › Transfer between devices › From a file
walk: normal: Settings › Your data › What's stored
walk: normal: Settings › Backups
walk: normal: Settings › Backups › Backup folder, Not chosen
--
PROBLEM: normal: normal: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 034.png)
walk: normal: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: normal: Settings › Contacts › People to check in on
walk: normal: Settings › Contacts › Birthdays in Plenty Calendar
PROBLEM: normal: normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Birthdays in Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 037.png)
PROBLEM: normal: normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 038.png)
walk: normal: Settings › Contacts › Find duplicates
walk: normal: Settings › Accounts
walk: normal: Settings › Accounts › This phone, 0 shown
walk: normal: Settings › Accounts › This phone, Hidden
--
Every problem found (4, each printed as PROBLEM when found):
  1. normal: normal: Settings › Your data › Transfer between devices › Send to a device nearby (over the page): Send to a device nearby: its last line is one word alone ('nearby'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 015.png)
  2. normal: normal: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 034.png)
  3. normal: normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Birthdays in Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 037.png)
  4. normal: normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 038.png)
```
## End of the log
```
> Task :app:mergeProjectDexTalkDebug
> Task :app:compressTalkDebugJavaRes NO-SOURCE
> Task :app:mergeTalkDebugJavaResource
> Task :app:mergeTalkDebugJniLibFolders
> Task :app:mergeTalkDebugNativeLibs

> Task :app:stripTalkDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libc++_shared.so, libplenty_talk.so. Run with --info option to learn more.

> Task :app:validateSigningTalkDebug
> Task :app:writeTalkDebugAppMetadata
> Task :app:writeTalkDebugSigningConfigVersions

> Task :app:packageTalkDebug
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createTalkDebugApkListingFileRedirect
> Task :app:assembleTalkDebug
> Task :app:assembleDebug
> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798230858719.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 1m
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Other ways to sync
walk: normal: Settings › Other ways to sync › Sync with another device, Off
walk: normal: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: normal: Settings › Other ways to sync › Sync through a folder, Off
walk: normal: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: normal: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: normal: Settings › Tabs
walk: normal: Settings › Tabs › Show the Messages tab
walk: normal: Settings › Tabs › Show the Contacts tab
walk: normal: Settings › Tabs › Open on, The tab used last
walk: normal: Settings › Messages
walk: normal: Settings › Messages › Show character count
walk: normal: Settings › Messages › Use simple characters
walk: normal: Settings › Messages › Enter key sends
walk: normal: Settings › Messages › Delivery reports
walk: normal: Settings › Messages › Send long texts as picture messages
walk: normal: Settings › Messages › Send group texts as picture messages
walk: normal: Settings › Messages › As big as my carrier allows
walk: normal: Settings › Messages › Message preview, First line
walk: normal: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows)
walk: normal: Settings › Messages › Copy button for codes
walk: normal: Settings › Messages › Tidy away codes after a day
walk: normal: Settings › Messages › Offer quick replies
walk: normal: Settings › Messages › Quick replies
walk: normal: Settings › Messages › Quick replies › Add
walk: normal: Settings › Messages › Quick replies › On my way,
walk: normal: Settings › Messages › Quick replies › Running late, be there soon,
walk: normal: Settings › Messages › Quick replies › Move down
walk: normal: Settings › Messages › Quick replies › Move up
walk: normal: Settings › Messages › Quick replies › Sounds good,
walk: normal: Settings › Messages › Quick replies › Thanks!,
walk: normal: Settings › Messages › Archived conversations
walk: normal: Settings › Messages › Keep chats archived
walk: normal: Settings › Messages › Use the recycle bin
walk: normal: Settings › Blocking and scams
walk: normal: Settings › Blocking and scams › Blocked numbers
walk: normal: Settings › Blocking and scams › Import blocked numbers
walk: normal: Settings › Blocking and scams › Blocked words
walk: normal: Settings › Blocking and scams › Blocked words › Block
walk: normal: Settings › Blocking and scams › Block numbers not in contacts
walk: normal: Settings › Blocking and scams › Block hidden numbers
walk: normal: Settings › Blocking and scams › Check calls and texts for scams
walk: normal: Settings › Blocking and scams › Send scam numbers to voicemail
walk: normal: Settings › Notifications
walk: normal: Settings › Notifications › Sounds for people and groups
walk: normal: Settings › Notifications › Muted conversations
walk: normal: Settings › Notifications › Notification settings
walk: normal: Settings › Permissions
walk: normal: Settings › Permissions › Contacts, Not allowed
walk: normal: Settings › Permissions › Texts, Not allowed
walk: normal: Settings › Permissions › Notifications, Allowed
walk: normal: Settings › Permissions › App permissions
walk: normal: Settings › Make it yours
walk: normal: Settings › Make it yours › Theme, True black
walk: normal: Settings › Make it yours › App colour
walk: normal: Settings › Make it yours › Accent
walk: normal: Settings › Make it yours › Same colours in every Plenty app
walk: normal: Settings › Make it yours › Style, Plenty
walk: normal: Settings › Make it yours › Corners, Round
walk: normal: Settings › Make it yours › Spacing, Normal
walk: normal: Settings › Make it yours › Names under the tabs, Always
walk: normal: Settings › Language and region
walk: normal: Settings › Language and region › Language, English
walk: normal: Settings › Language and region › Region, As the phone: Australia
walk: normal: Settings › About
walk: normal: Settings › About › App version, 0.24.9
walk: normal: Settings › About › Core version, 0.34.8
walk: normal: Settings › About › Made by, Plenty Software
walk: normal: Settings › About › What's new
walk: normal: Settings › About › Privacy
walk: normal: Settings › Plenty Software
looks at the screen: 1422; shard 2 of 2 walked 10 of the 20 top-level Settings rows it saw
68 screenshots, 0 problems: out/report.md
```
