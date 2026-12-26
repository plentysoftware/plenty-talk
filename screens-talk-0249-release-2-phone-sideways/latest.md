# screens-talk-0249-release-2-phone-sideways: success

- commit: 7cd0fa82f32f746c6ddb82718f4a4d217527b5c9
- ref: talk-0249-release-2
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51886737743
- pictures: in the run's downloads (14 days)
- time: 2026-12-26T05:52:53Z

## Errors
```
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798254151767.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 1m 15s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: sideways: Settings › Plenty Connect
walk: sideways: Settings › Plenty Connect › Join Plenty Connect
walk: sideways: Settings › Contacts
walk: sideways: Settings › Contacts › Tapping a contact, Opens their page
walk: sideways: Settings › Contacts › Use nickname first
walk: sideways: Settings › Contacts › Name to show, First name
walk: sideways: Settings › Contacts › Import contacts from a file
walk: sideways: Settings › Contacts › Merge duplicate contacts
walk: sideways: Settings › Contacts › Show private contacts
walk: sideways: Settings › Contacts › Start names with surname
walk: sideways: Settings › Contacts › Format phone numbers
walk: sideways: Settings › Contacts › Only contacts with numbers
walk: sideways: Settings › Contacts › Show contact photos
walk: sideways: Settings › Contacts › Show numbers in the list
walk: sideways: Settings › Contacts › Emergency contacts
walk: sideways: Settings › Contacts › Emergency contacts › Emergency information on your phone
walk: sideways: Settings › Contacts › People to check in on
walk: sideways: Settings › Contacts › Birthdays in Plenty Calendar
walk: sideways: Settings › Contacts › Find duplicates
walk: sideways: Settings › Notifications
walk: sideways: Settings › Notifications › Notification settings
walk: sideways: Settings › Permissions
walk: sideways: Settings › Permissions › Contacts, Not allowed
walk: sideways: Settings › Permissions › Phone, Not allowed
walk: sideways: Settings › Permissions › Notifications, Allowed
walk: sideways: Settings › Permissions › Nearby devices, Not allowed
walk: sideways: Settings › Permissions › App permissions
walk: sideways: Settings › Format
walk: sideways: Settings › Format › Date format, Region default: 26/12/2026
walk: sideways: Settings › Format › Time format, Region default: 12-hour
walk: sideways: Settings › About
walk: sideways: Settings › About › App version, 0.24.9
walk: sideways: Settings › About › Core version, 0.34.8
walk: sideways: Settings › About › Made by, Plenty Software
walk: sideways: Settings › About › What's new
walk: sideways: Settings › About › Privacy
looks at the screen: 1238; shard 3 of 3 walked 6 of the 21 top-level Settings rows it saw
33 screenshots, 0 problems: out/report.md
```
