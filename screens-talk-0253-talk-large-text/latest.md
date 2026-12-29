# screens-talk-0253-talk-large-text: failure

- commit: 5d9ed944907767fd5085c27f1603968b4fbfc2e4
- ref: talk-0253
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52595568001
- pictures: in the run's downloads (14 days)
- time: 2026-12-29T21:20:46Z

## Errors
```
PROBLEM: large-text: large-text: Settings › Accessibility › Simple mode. Off by default. Bigger and calmer; nothing important goes (switched): Simple mode: its words touch the screen's right edge (x 12 to 320), outside the page's margins (picture 066.png)
walk: large-text: Settings › Accessibility › Simple mode
walk: large-text: Settings › Accessibility › Phone's accessibility settings
looks at the screen: 1319; shard 1 of 5 walked 6 of the 22 top-level Settings rows it saw
67 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. large-text: large-text: Settings › Accessibility › Simple mode. Off by default. Bigger and calmer; nothing important goes (switched): Simple mode: its words touch the screen's right edge (x 12 to 320), outside the page's margins (picture 066.png)
=== shard 2 of 5
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798572520334.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 44s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: large-text: Settings › Tabs
walk: large-text: Settings › Tabs › Show the Calls tab
walk: large-text: Settings › Tabs › Show the Messages tab
walk: large-text: Settings › Tabs › Show the Contacts tab
walk: large-text: Settings › Tabs › Open on, The tab used last
walk: large-text: Settings › Contact list
walk: large-text: Settings › Contact list › Tapping a contact, Opens their page
walk: large-text: Settings › Contact list › Use nickname first
walk: large-text: Settings › Contact list › Name to show, First name
walk: large-text: Settings › Contact list › Import contacts from a file
walk: large-text: Settings › Contact list › Merge duplicate contacts
walk: large-text: Settings › Contact list › Show private contacts
walk: large-text: Settings › Contact list › Start names with surname
walk: large-text: Settings › Contact list › Format phone numbers
walk: large-text: Settings › Contact list › Only contacts with numbers
walk: large-text: Settings › Contact list › Show contact photos
walk: large-text: Settings › Contact list › Show numbers in the list
walk: large-text: Settings › Contact list › Emergency contacts
walk: large-text: Settings › Contact list › Emergency contacts › Emergency information on your phone
walk: large-text: Settings › Contact list › People to check in on
walk: large-text: Settings › Contact list › Birthdays in Plenty Calendar
walk: large-text: Settings › Contact list › Find duplicates
walk: large-text: Settings › Notifications
walk: large-text: Settings › Notifications › Sounds for people and groups
walk: large-text: Settings › Notifications › Muted conversations
walk: large-text: Settings › Notifications › Notification settings
walk: large-text: Settings › About
walk: large-text: Settings › About › App version, 0.25.2
walk: large-text: Settings › About › Core version, 0.35.0
walk: large-text: Settings › About › Made by, Plenty Software
walk: large-text: Settings › About › What's new
looks at the screen: 1053; shard 5 of 5 walked 4 of the 22 top-level Settings rows it saw
35 screenshots, 0 problems: out/report.md
```
