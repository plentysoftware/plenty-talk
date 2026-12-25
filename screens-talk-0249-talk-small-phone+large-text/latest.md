# screens-talk-0249-talk-small-phone+large-text: failure

- commit: daf3661873235f58e69b363d3901b09e7ec74464
- ref: talk-0249
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51843727619
- pictures: in the run's downloads (14 days)
- time: 2026-12-25T22:11:20Z

## Errors
```
PROBLEM: small-phone+large-text: small-phone+large-text: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password (over the page): Lock the sync files: its last line is one word alone ('files'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 018.png)
walk: small-phone+large-text: Settings › Calls and dialpad
walk: small-phone+large-text: Settings › Calls and dialpad › Show "Needs you"
walk: small-phone+large-text: Settings › Calls and dialpad › Group calls from the same person
walk: small-phone+large-text: Settings › Calls and dialpad › Ask before calling
--
PROBLEM: small-phone+large-text: small-phone+large-text: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 054.png)
walk: small-phone+large-text: Settings › Contacts › Find duplicates
walk: small-phone+large-text: Settings › Notifications
walk: small-phone+large-text: Settings › Notifications › Sounds for people and groups
walk: small-phone+large-text: Settings › Notifications › Muted conversations
--
Every problem found (2, each printed as PROBLEM when found):
  1. small-phone+large-text: small-phone+large-text: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password (over the page): Lock the sync files: its last line is one word alone ('files'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 018.png)
  2. small-phone+large-text: small-phone+large-text: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 054.png)
=== shard 2 of 3
    Building x86_64 (x86_64-linux-android)
--
PROBLEM: small-phone+large-text: small-phone+large-text: Settings › Backups › Password for backups (over the page): Password for backups: its last line is one word alone ('backups'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 015.png)
walk: small-phone+large-text: Settings › Backups › Back up now, Never
walk: small-phone+large-text: Settings › Messages
walk: small-phone+large-text: Settings › Messages › Show character count
walk: small-phone+large-text: Settings › Messages › Use simple characters
--
PROBLEM: small-phone+large-text: small-phone+large-text: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows) (over the page): On the lock screen: its last line is one word alone ('screen'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 026.png)
walk: small-phone+large-text: Settings › Messages › Copy button for codes
walk: small-phone+large-text: Settings › Messages › Tidy away codes after a day
walk: small-phone+large-text: Settings › Messages › Offer quick replies
walk: small-phone+large-text: Settings › Messages › Quick replies
--
Every problem found (2, each printed as PROBLEM when found):
  1. small-phone+large-text: small-phone+large-text: Settings › Backups › Password for backups (over the page): Password for backups: its last line is one word alone ('backups'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 015.png)
  2. small-phone+large-text: small-phone+large-text: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows) (over the page): On the lock screen: its last line is one word alone ('screen'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 026.png)
```
## End of the log
```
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
walk: small-phone+large-text: Settings › Backups
walk: small-phone+large-text: Settings › Backups › Backup folder, Not chosen
walk: small-phone+large-text: Settings › Backups › How often, Off
walk: small-phone+large-text: Settings › Backups › Keep, The newest 7
walk: small-phone+large-text: Settings › Backups › Password for backups
PROBLEM: small-phone+large-text: small-phone+large-text: Settings › Backups › Password for backups (over the page): Password for backups: its last line is one word alone ('backups'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 015.png)
walk: small-phone+large-text: Settings › Backups › Back up now, Never
walk: small-phone+large-text: Settings › Messages
walk: small-phone+large-text: Settings › Messages › Show character count
walk: small-phone+large-text: Settings › Messages › Use simple characters
walk: small-phone+large-text: Settings › Messages › Enter key sends
walk: small-phone+large-text: Settings › Messages › Delivery reports
walk: small-phone+large-text: Settings › Messages › Send long texts as picture messages
walk: small-phone+large-text: Settings › Messages › Send group texts as picture messages
walk: small-phone+large-text: Settings › Messages › As big as my carrier allows
walk: small-phone+large-text: Settings › Messages › Message preview, First line
walk: small-phone+large-text: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows)
PROBLEM: small-phone+large-text: small-phone+large-text: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows) (over the page): On the lock screen: its last line is one word alone ('screen'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 026.png)
walk: small-phone+large-text: Settings › Messages › Copy button for codes
walk: small-phone+large-text: Settings › Messages › Tidy away codes after a day
walk: small-phone+large-text: Settings › Messages › Offer quick replies
walk: small-phone+large-text: Settings › Messages › Quick replies
walk: small-phone+large-text: Settings › Messages › Quick replies › Add
walk: small-phone+large-text: Settings › Messages › Quick replies › On my way,
walk: small-phone+large-text: Settings › Messages › Quick replies › Running late, be there soon,
walk: small-phone+large-text: Settings › Messages › Quick replies › Move down
walk: small-phone+large-text: Settings › Messages › Quick replies › Move up
walk: small-phone+large-text: Settings › Messages › Quick replies › Sounds good,
walk: small-phone+large-text: Settings › Messages › Quick replies › Thanks!,
walk: small-phone+large-text: Settings › Messages › Archived conversations
walk: small-phone+large-text: Settings › Messages › Keep chats archived
walk: small-phone+large-text: Settings › Messages › Use the recycle bin
walk: small-phone+large-text: Settings › Accounts
walk: small-phone+large-text: Settings › Accounts › This phone, 0 shown
walk: small-phone+large-text: Settings › Accounts › This phone, Hidden
walk: small-phone+large-text: Settings › Accounts › New contacts go to, This phone
walk: small-phone+large-text: Settings › Permissions
walk: small-phone+large-text: Settings › Permissions › Contacts, Not allowed
walk: small-phone+large-text: Settings › Permissions › Phone, Not allowed
walk: small-phone+large-text: Settings › Permissions › Texts, Not allowed
walk: small-phone+large-text: Settings › Permissions › Notifications, Allowed
walk: small-phone+large-text: Settings › Permissions › Nearby devices, Not allowed
walk: small-phone+large-text: Settings › Permissions › App permissions
walk: small-phone+large-text: Settings › Language and region
walk: small-phone+large-text: Settings › Language and region › Language, English
walk: small-phone+large-text: Settings › Language and region › Region, As the phone: Australia
walk: small-phone+large-text: Settings › Format
walk: small-phone+large-text: Settings › Format › Date format, Region default: 25/12/2026
walk: small-phone+large-text: Settings › Format › Time format, Region default: 12-hour
looks at the screen: 1101; shard 3 of 3 walked 6 of the 22 top-level Settings rows it saw
51 screenshots, 2 problems: out/report.md
Every problem found (2, each printed as PROBLEM when found):
  1. small-phone+large-text: small-phone+large-text: Settings › Backups › Password for backups (over the page): Password for backups: its last line is one word alone ('backups'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 015.png)
  2. small-phone+large-text: small-phone+large-text: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows) (over the page): On the lock screen: its last line is one word alone ('screen'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 026.png)
```
