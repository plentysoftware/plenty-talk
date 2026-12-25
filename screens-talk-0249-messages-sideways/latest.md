# screens-talk-0249-messages-sideways: failure

- commit: daf3661873235f58e69b363d3901b09e7ec74464
- ref: talk-0249
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51843727619
- pictures: in the run's downloads (14 days)
- time: 2026-12-25T22:13:12Z

## Errors
```
PROBLEM: sideways: sideways: first open 3: Use Messages for texts: its last line is one word alone ('texts'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 004.png)
walk: sideways: Settings › Other ways to sync
walk: sideways: Settings › Other ways to sync › Sync with another device, Off
walk: sideways: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: sideways: Settings › Other ways to sync › Sync through a folder, Off
--
Every problem found (1, each printed as PROBLEM when found):
  1. sideways: sideways: first open 3: Use Messages for texts: its last line is one word alone ('texts'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 004.png)
=== shard 2 of 3
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
--
PROBLEM: sideways: sideways: first open 3: Use Messages for texts: its last line is one word alone ('texts'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 004.png)
walk: sideways: Settings › Plenty Connect
walk: sideways: Settings › Plenty Connect › Join Plenty Connect
walk: sideways: Settings › Your data
walk: sideways: Settings › Your data › Choose what to export
--
Every problem found (1, each printed as PROBLEM when found):
  1. sideways: sideways: first open 3: Use Messages for texts: its last line is one word alone ('texts'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 004.png)
=== shard 3 of 3
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
--
PROBLEM: sideways: sideways: first open 3: Use Messages for texts: its last line is one word alone ('texts'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 004.png)
walk: sideways: Settings › Backups
walk: sideways: Settings › Backups › Backup folder, Not chosen
walk: sideways: Settings › Backups › How often, Off
walk: sideways: Settings › Backups › Keep, The newest 7
--
Every problem found (1, each printed as PROBLEM when found):
  1. sideways: sideways: first open 3: Use Messages for texts: its last line is one word alone ('texts'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 004.png)
```
## End of the log
```
> Task :app:assemblePhoneDebug
> Task :app:preTalkDebugBuild UP-TO-DATE
> Task :app:mergeTalkDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateTalkDebugResValues
> Task :app:generateTalkDebugResources
> Task :app:packageTalkDebugResources
> Task :app:processTalkDebugNavigationResources
> Task :app:parseTalkDebugLocalResources
> Task :app:generateTalkDebugRFile
> Task :app:compileTalkDebugKotlin NO-SOURCE
> Task :app:javaPreCompileTalkDebug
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
PROBLEM: sideways: sideways: first open 3: Use Messages for texts: its last line is one word alone ('texts'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 004.png)
walk: sideways: Settings › Backups
walk: sideways: Settings › Backups › Backup folder, Not chosen
walk: sideways: Settings › Backups › How often, Off
walk: sideways: Settings › Backups › Keep, The newest 7
walk: sideways: Settings › Backups › Password for backups
walk: sideways: Settings › Backups › Back up now, Never
walk: sideways: Settings › Recycle bin
walk: sideways: Settings › Recycle bin › Use the recycle bin
walk: sideways: Settings › Blocking and scams
walk: sideways: Settings › Blocking and scams › Blocked numbers
walk: sideways: Settings › Blocking and scams › Import blocked numbers
walk: sideways: Settings › Blocking and scams › Blocked words
walk: sideways: Settings › Blocking and scams › Blocked words › Block
walk: sideways: Settings › Blocking and scams › Block numbers not in contacts
walk: sideways: Settings › Blocking and scams › Block hidden numbers
walk: sideways: Settings › Blocking and scams › Check calls and texts for scams
walk: sideways: Settings › Blocking and scams › Send scam numbers to voicemail
walk: sideways: Settings › Notifications
walk: sideways: Settings › Notifications › Sounds for people and groups
walk: sideways: Settings › Notifications › Muted conversations
walk: sideways: Settings › Notifications › Notification settings
walk: sideways: Settings › Format
walk: sideways: Settings › Format › Date format, Region default: 25/12/2026
walk: sideways: Settings › Format › Time format, Region default: 12-hour
walk: sideways: Settings › Plenty Software
looks at the screen: 932; shard 3 of 3 walked 6 of the 20 top-level Settings rows it saw
28 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. sideways: sideways: first open 3: Use Messages for texts: its last line is one word alone ('texts'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 004.png)
```
