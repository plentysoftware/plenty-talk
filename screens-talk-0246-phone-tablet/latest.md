# screens-talk-0246-phone-tablet: failure

- commit: 8552c1ed6f630ae60e966c4ea2e40bf7aeb3f267
- ref: talk-0246
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51616309650
- pictures: in the run's downloads (14 days)
- time: 2026-12-24T18:00:48Z

## Errors
```
PROBLEM: tablet: Settings › Your data › Select all: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 016.png)
walk: tablet: Settings › Your data › Select none
walk: tablet: Settings › Your data › Export
walk: tablet: Settings › Your data › Choose what to import
walk: tablet: Settings › Your data › Transfer between devices
--
Every problem found (1, each printed as PROBLEM when found):
  1. tablet: Settings › Your data › Select all: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 016.png)
=== shard 2 of 2
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798127026408.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 48s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: tablet: Settings › Other ways to sync
walk: tablet: Settings › Other ways to sync › Sync with another device, Off
walk: tablet: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: tablet: Settings › Backups
walk: tablet: Settings › Backups › Backup folder, Not chosen
walk: tablet: Settings › Backups › How often, Off
walk: tablet: Settings › Backups › Keep, The newest 7
walk: tablet: Settings › Backups › Password for backups
walk: tablet: Settings › Backups › Back up now, Never
walk: tablet: Settings › Tabs
walk: tablet: Settings › Tabs › Show the Calls tab
walk: tablet: Settings › Tabs › Show the Contacts tab
walk: tablet: Settings › Tabs › Open on, The tab used last
walk: tablet: Settings › Voicemail
walk: tablet: Settings › Voicemail › Voicemail messages
walk: tablet: Settings › Blocking and scams
walk: tablet: Settings › Blocking and scams › Blocked numbers
walk: tablet: Settings › Blocking and scams › Import blocked numbers
walk: tablet: Settings › Blocking and scams › Block numbers not in contacts
walk: tablet: Settings › Blocking and scams › Block hidden numbers
walk: tablet: Settings › Blocking and scams › Silence unknown callers
walk: tablet: Settings › Blocking and scams › Check calls and texts for scams
walk: tablet: Settings › Blocking and scams › Send scam numbers to voicemail
walk: tablet: Settings › Notifications
walk: tablet: Settings › Notifications › Notification settings
walk: tablet: Settings › Make it yours
walk: tablet: Settings › Make it yours › Theme, True black
walk: tablet: Settings › Make it yours › App colour
walk: tablet: Settings › Make it yours › Accent
walk: tablet: Settings › Make it yours › Same colours in every Plenty app
walk: tablet: Settings › Make it yours › Style, Plenty
walk: tablet: Settings › Make it yours › Corners, Round
walk: tablet: Settings › Make it yours › Spacing, Normal
walk: tablet: Settings › Make it yours › Names under the tabs, Always
walk: tablet: Settings › Language and region
walk: tablet: Settings › Language and region › Language, English
walk: tablet: Settings › Language and region › Region, As the phone: Australia
walk: tablet: Settings › Privacy and security
walk: tablet: Settings › Privacy and security › App lock, Off
walk: tablet: Settings › Privacy and security › Hide from screenshots
walk: tablet: Settings › About
walk: tablet: Settings › About › App version, 0.24.6
walk: tablet: Settings › About › Core version, 0.34.6
walk: tablet: Settings › About › Made by, Plenty Software
walk: tablet: Settings › About › What's new
walk: tablet: Settings › About › Privacy
looks at the screen: 987; shard 2 of 2 walked 10 of the 21 top-level Settings rows it saw
49 screenshots, 0 problems: out/report.md
```
