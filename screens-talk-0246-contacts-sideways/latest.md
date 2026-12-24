# screens-talk-0246-contacts-sideways: failure

- commit: 93f5f72cf14908912a6cda034a8c6e31d6915c8b
- ref: talk-0246
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51663101941
- pictures: in the run's downloads (14 days)
- time: 2026-12-24T23:00:29Z

## Errors
```
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798145364946.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 31s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: sideways: Settings › Plenty Connect
walk: sideways: Settings › Plenty Connect › Join Plenty Connect
walk: sideways: Settings › Your data
walk: sideways: Settings › Your data › Choose what to export
walk: sideways: Settings › Your data › Choose what to import
walk: sideways: Settings › Your data › Transfer between devices
walk: sideways: Settings › Your data › Transfer between devices › Save to a folder
walk: sideways: Settings › Your data › Transfer between devices › Share
walk: sideways: Settings › Your data › Transfer between devices › Send to a device nearby
walk: sideways: Settings › Your data › Transfer between devices › From a file
walk: sideways: Settings › Your data › What's stored
walk: sideways: Settings › Recycle bin
walk: sideways: Settings › Recycle bin › Use the recycle bin
walk: sideways: Settings › Blocking and scams
walk: sideways: Settings › Blocking and scams › Blocked numbers
walk: sideways: Settings › Blocking and scams › Import blocked numbers
walk: sideways: Settings › Blocking and scams › Block numbers not in contacts
walk: sideways: Settings › Blocking and scams › Block hidden numbers
walk: sideways: Settings › Notifications
walk: sideways: Settings › Notifications › Notification settings
walk: sideways: Settings › Make it yours
walk: sideways: Settings › Make it yours › Theme, True black
walk: sideways: Settings › Make it yours › App colour
walk: sideways: Settings › Make it yours › Accent
walk: sideways: Settings › Make it yours › Same colours in every Plenty app
walk: sideways: Settings › Make it yours › Style, Plenty
walk: sideways: Settings › Make it yours › Corners, Round
walk: sideways: Settings › Make it yours › Spacing, Normal
walk: sideways: Settings › Language and region
walk: sideways: Settings › Language and region › Language, English
walk: sideways: Settings › Language and region › Region, As the phone: Australia
walk: sideways: Settings › Privacy and security
walk: sideways: Settings › Privacy and security › App lock, Off
walk: sideways: Settings › Privacy and security › Hide from screenshots
walk: sideways: Settings › About
walk: sideways: Settings › About › App version, 0.24.6
walk: sideways: Settings › About › Core version, 0.34.6
walk: sideways: Settings › About › Made by, Plenty Software
walk: sideways: Settings › About › What's new
walk: sideways: Settings › About › Privacy
looks at the screen: 1184; shard 1 of 2 walked 9 of the 18 top-level Settings rows it saw
37 screenshots, 0 problems: out/report.md
```
