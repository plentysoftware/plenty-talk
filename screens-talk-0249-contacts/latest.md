# screens-talk-0249-contacts: failure

- commit: daf3661873235f58e69b363d3901b09e7ec74464
- ref: talk-0249
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51843727619
- pictures: in the run's downloads (14 days)
- time: 2026-12-25T22:13:30Z

## Errors
```
PROBLEM: normal: normal: Settings › Your data › Transfer between devices › Send to a device nearby (over the page): Send to a device nearby: its last line is one word alone ('nearby'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 014.png)
walk: normal: Settings › Your data › Transfer between devices › From a file
walk: normal: Settings › Your data › What's stored
walk: normal: Settings › Backups
walk: normal: Settings › Backups › Backup folder, Not chosen
--
Every problem found (1, each printed as PROBLEM when found):
  1. normal: normal: Settings › Your data › Transfer between devices › Send to a device nearby (over the page): Send to a device nearby: its last line is one word alone ('nearby'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 014.png)
=== shard 2 of 2
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
--
PROBLEM: normal: normal: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 025.png)
walk: normal: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: normal: Settings › Contacts › People to check in on
walk: normal: Settings › Contacts › Birthdays in Plenty Calendar
PROBLEM: normal: normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Birthdays in Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 028.png)
PROBLEM: normal: normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 029.png)
walk: normal: Settings › Contacts › Find duplicates
walk: normal: Settings › Blocking and scams
walk: normal: Settings › Blocking and scams › Blocked numbers
walk: normal: Settings › Blocking and scams › Import blocked numbers
--
Every problem found (3, each printed as PROBLEM when found):
  1. normal: normal: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 025.png)
  2. normal: normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Birthdays in Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 028.png)
  3. normal: normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 029.png)
```
## End of the log
```
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processTalkDebugManifest
/home/runner/work/plenty-talk/plenty-talk/android/app/build/intermediates/merged_manifest/talkDebug/processTalkDebugMainManifest/AndroidManifest.xml:17:5-75 Warning:
	Element uses-permission#android.permission.READ_PHONE_STATE at AndroidManifest.xml:17:5-75 duplicated with element declared at AndroidManifest.xml:16:5-75
/home/runner/work/plenty-talk/plenty-talk/android/app/build/intermediates/merged_manifest/talkDebug/processTalkDebugMainManifest/AndroidManifest.xml:17:5-75 Warning:
	Element uses-permission#android.permission.READ_PHONE_STATE at AndroidManifest.xml:17:5-75 duplicated with element declared at AndroidManifest.xml:16:5-75

> Task :app:processTalkDebugManifestForPackage
> Task :app:processTalkDebugResources
> Task :app:dexBuilderTalkDebug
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
walk: normal: Settings › Contacts
walk: normal: Settings › Contacts › Tapping a contact, Opens their page
walk: normal: Settings › Contacts › Use nickname first
walk: normal: Settings › Contacts › Name to show, First name
walk: normal: Settings › Contacts › Import contacts from a file
walk: normal: Settings › Contacts › Merge duplicate contacts
walk: normal: Settings › Contacts › Show private contacts
walk: normal: Settings › Contacts › Start names with surname
walk: normal: Settings › Contacts › Format phone numbers
walk: normal: Settings › Contacts › Only contacts with numbers
walk: normal: Settings › Contacts › Show contact photos
walk: normal: Settings › Contacts › Show numbers in the list
walk: normal: Settings › Contacts › Emergency contacts
PROBLEM: normal: normal: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 025.png)
walk: normal: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: normal: Settings › Contacts › People to check in on
walk: normal: Settings › Contacts › Birthdays in Plenty Calendar
PROBLEM: normal: normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Birthdays in Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 028.png)
PROBLEM: normal: normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 029.png)
walk: normal: Settings › Contacts › Find duplicates
walk: normal: Settings › Blocking and scams
walk: normal: Settings › Blocking and scams › Blocked numbers
walk: normal: Settings › Blocking and scams › Import blocked numbers
walk: normal: Settings › Blocking and scams › Block numbers not in contacts
walk: normal: Settings › Blocking and scams › Block hidden numbers
walk: normal: Settings › Notifications
walk: normal: Settings › Notifications › Notification settings
walk: normal: Settings › Permissions
walk: normal: Settings › Permissions › Contacts, Not allowed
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
looks at the screen: 1191; shard 2 of 2 walked 9 of the 18 top-level Settings rows it saw
50 screenshots, 3 problems: out/report.md
Every problem found (3, each printed as PROBLEM when found):
  1. normal: normal: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 025.png)
  2. normal: normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Birthdays in Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 028.png)
  3. normal: normal: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 029.png)
```
