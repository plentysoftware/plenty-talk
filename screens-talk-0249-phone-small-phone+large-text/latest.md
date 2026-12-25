# screens-talk-0249-phone-small-phone+large-text: failure

- commit: daf3661873235f58e69b363d3901b09e7ec74464
- ref: talk-0249
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51843727619
- pictures: in the run's downloads (14 days)
- time: 2026-12-25T22:12:09Z

## Errors
```
PROBLEM: small-phone+large-text: small-phone+large-text: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password (over the page): Lock the sync files: its last line is one word alone ('files'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 014.png)
walk: small-phone+large-text: Settings › Recycle bin
walk: small-phone+large-text: Settings › Recycle bin › Use the recycle bin
walk: small-phone+large-text: Settings › Calls and dialpad
walk: small-phone+large-text: Settings › Calls and dialpad › Show "Needs you"
--
Every problem found (1, each printed as PROBLEM when found):
  1. small-phone+large-text: small-phone+large-text: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password (over the page): Lock the sync files: its last line is one word alone ('files'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 014.png)
=== shard 2 of 3
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
--
PROBLEM: small-phone+large-text: small-phone+large-text: Settings › Backups › Password for backups (over the page): Password for backups: its last line is one word alone ('backups'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 018.png)
walk: small-phone+large-text: Settings › Backups › Back up now, Never
walk: small-phone+large-text: Settings › Tabs
walk: small-phone+large-text: Settings › Tabs › Show the Calls tab
walk: small-phone+large-text: Settings › Tabs › Show the Contacts tab
--
Every problem found (1, each printed as PROBLEM when found):
  1. small-phone+large-text: small-phone+large-text: Settings › Backups › Password for backups (over the page): Password for backups: its last line is one word alone ('backups'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 018.png)
=== shard 3 of 3
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
--
PROBLEM: small-phone+large-text: small-phone+large-text: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 025.png)
walk: small-phone+large-text: Settings › Contacts › Find duplicates
walk: small-phone+large-text: Settings › Notifications
walk: small-phone+large-text: Settings › Notifications › Notification settings
walk: small-phone+large-text: Settings › Permissions
--
Every problem found (1, each printed as PROBLEM when found):
  1. small-phone+large-text: small-phone+large-text: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 025.png)
```
## End of the log
```
> Task :app:compileTalkDebugJavaWithJavac
> Task :app:generateTalkDebugAssets UP-TO-DATE
> Task :app:mergeTalkDebugAssets
> Task :app:compressTalkDebugAssets
> Task :app:generateTalkDebugGlobalSynthetics
> Task :app:checkTalkDebugDuplicateClasses
> Task :app:desugarTalkDebugFileDependencies
> Task :app:mergeExtDexTalkDebug
> Task :app:mergeLibDexTalkDebug
> Task :app:checkTalkDebugAarMetadata
> Task :app:mapTalkDebugSourceSetPaths
> Task :app:compileTalkDebugNavigationResources
> Task :app:mergeTalkDebugResources
> Task :app:createTalkDebugCompatibleScreenManifests
> Task :app:extractDeepLinksTalkDebug

> Task :app:processTalkDebugMainManifest
/home/runner/work/plenty-talk/plenty-talk/android/app/src/talk/AndroidManifest.xml:30:5-75 Warning:
	Element uses-permission#android.permission.READ_PHONE_STATE at AndroidManifest.xml:30:5-75 duplicated with element declared at AndroidManifest.xml:6:5-75
/home/runner/work/plenty-talk/plenty-talk/android/app/src/main/AndroidManifest.xml:40:9-42 Warning:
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
walk: small-phone+large-text: Settings › Plenty Connect
walk: small-phone+large-text: Settings › Plenty Connect › Join Plenty Connect
walk: small-phone+large-text: Settings › Contacts
walk: small-phone+large-text: Settings › Contacts › Tapping a contact, Opens their page
walk: small-phone+large-text: Settings › Contacts › Use nickname first
walk: small-phone+large-text: Settings › Contacts › Name to show, First name
walk: small-phone+large-text: Settings › Contacts › Import contacts from a file
walk: small-phone+large-text: Settings › Contacts › Merge duplicate contacts
walk: small-phone+large-text: Settings › Contacts › Show private contacts
walk: small-phone+large-text: Settings › Contacts › Start names with surname
walk: small-phone+large-text: Settings › Contacts › Format phone numbers
walk: small-phone+large-text: Settings › Contacts › Only contacts with numbers
walk: small-phone+large-text: Settings › Contacts › Show contact photos
walk: small-phone+large-text: Settings › Contacts › Show numbers in the list
walk: small-phone+large-text: Settings › Contacts › Emergency contacts
walk: small-phone+large-text: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: small-phone+large-text: Settings › Contacts › People to check in on
walk: small-phone+large-text: Settings › Contacts › Birthdays in Plenty Calendar
PROBLEM: small-phone+large-text: small-phone+large-text: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 025.png)
walk: small-phone+large-text: Settings › Contacts › Find duplicates
walk: small-phone+large-text: Settings › Notifications
walk: small-phone+large-text: Settings › Notifications › Notification settings
walk: small-phone+large-text: Settings › Permissions
walk: small-phone+large-text: Settings › Permissions › Contacts, Not allowed
walk: small-phone+large-text: Settings › Permissions › Phone, Not allowed
walk: small-phone+large-text: Settings › Permissions › Notifications, Allowed
walk: small-phone+large-text: Settings › Permissions › Nearby devices, Not allowed
walk: small-phone+large-text: Settings › Permissions › App permissions
walk: small-phone+large-text: Settings › Format
walk: small-phone+large-text: Settings › Format › Date format, Region default: 25/12/2026
walk: small-phone+large-text: Settings › Format › Time format, Region default: 12-hour
walk: small-phone+large-text: Settings › About
walk: small-phone+large-text: Settings › About › App version, 0.24.9
walk: small-phone+large-text: Settings › About › Core version, 0.34.8
walk: small-phone+large-text: Settings › About › Made by, Plenty Software
walk: small-phone+large-text: Settings › About › What's new
walk: small-phone+large-text: Settings › About › Privacy
looks at the screen: 1069; shard 3 of 3 walked 6 of the 21 top-level Settings rows it saw
34 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. small-phone+large-text: small-phone+large-text: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 025.png)
```
