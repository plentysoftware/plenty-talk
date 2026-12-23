# screens-talk-0242-phone-large-text: failure

- commit: 219d88fccd596b86cb30c9b4533c5a2518652a80
- ref: talk-0242
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51371109995
- pictures: in the run's downloads (14 days)
- time: 2026-12-23T16:44:14Z

## Errors
```
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798041546654.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 47s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: large-text: Settings › Other ways to sync
walk: large-text: Settings › Other ways to sync › Sync with another device, Off
walk: large-text: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: large-text: Settings › Other ways to sync › Sync through a folder, Off
walk: large-text: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: large-text: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: large-text: Settings › Recycle bin
walk: large-text: Settings › Recycle bin › Use the recycle bin
walk: large-text: Settings › Voicemail
walk: large-text: Settings › Voicemail › Voicemail messages
walk: large-text: Settings › Accounts
walk: large-text: Settings › Accounts › This phone, 0 shown
walk: large-text: Settings › Accounts › This phone, Hidden
walk: large-text: Settings › Accounts › New contacts go to, This phone
walk: large-text: Settings › Make it yours
walk: large-text: Settings › Make it yours › Theme, True black
walk: large-text: Settings › Make it yours › App colour
walk: large-text: Settings › Make it yours › Accent
walk: large-text: Settings › Make it yours › Same colours in every Plenty app
walk: large-text: Settings › Make it yours › Style, Plenty
walk: large-text: Settings › Make it yours › Corners, Round
walk: large-text: Settings › Make it yours › Spacing, Normal
walk: large-text: Settings › Make it yours › Names under the tabs, Always
walk: large-text: Settings › Format
walk: large-text: Settings › Format › Date format, Region default: 23/12/2026
walk: large-text: Settings › Format › Time format, Region default: 12-hour
walk: large-text: Settings › About
walk: large-text: Settings › About › App version, 0.24.2
walk: large-text: Settings › About › Core version, 0.34.3
walk: large-text: Settings › About › Made by, Plenty Software
walk: large-text: Settings › About › What's new
walk: large-text: Settings › About › Privacy
looks at the screen: 795; shard 2 of 3 walked 7 of the 21 top-level Settings rows it saw
35 screenshots, 0 problems: out/report.md
```
