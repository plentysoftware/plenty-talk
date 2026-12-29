# household-talk-0253: failure

- commit: 7a6eed72aa45abb52e273adaa48dfc9490f4b3e1
- ref: talk-0253
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52627729106
- time: 2026-12-29T23:16:17Z

## Errors
```
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1798584022879.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 33s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
=== shard 2 of 5
screenshots allowed (shared_prefs/Prefs.xml)
=== shard 7 of 5
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Backups
walk: normal: Settings › Backups › Backup folder, Not chosen
walk: normal: Settings › Backups › How often, Off
walk: normal: Settings › Backups › Keep, The newest 7
walk: normal: Settings › Backups › Password for backups
walk: normal: Settings › Backups › Back up now, Never
walk: normal: Settings › Calls and dialpad
walk: normal: Settings › Calls and dialpad › Show "Needs you"
walk: normal: Settings › Calls and dialpad › Group calls from the same person
walk: normal: Settings › Calls and dialpad › Ask before calling
walk: normal: Settings › Calls and dialpad › Turn the screen off at your ear
walk: normal: Settings › Calls and dialpad › Tap to answer
walk: normal: Settings › Calls and dialpad › Incoming calls full screen
walk: normal: Settings › Calls and dialpad › Speed dial
walk: normal: Settings › Calls and dialpad › Speed dial › Set
walk: normal: Settings › Calls and dialpad › Speed dial › 2, Not set
walk: normal: Settings › Calls and dialpad › Speed dial › 3, Not set
walk: normal: Settings › Calls and dialpad › Speed dial › 4, Not set
walk: normal: Settings › Calls and dialpad › Speed dial › 5, Not set
walk: normal: Settings › Calls and dialpad › Speed dial › 6, Not set
walk: normal: Settings › Calls and dialpad › Speed dial › 7, Not set
walk: normal: Settings › Calls and dialpad › Speed dial › 8, Not set
walk: normal: Settings › Calls and dialpad › Speed dial › 9, Not set
walk: normal: Settings › Calls and dialpad › Open the dialpad when the app opens
walk: normal: Settings › Calls and dialpad › Hide dialpad numbers
walk: normal: Settings › Calls and dialpad › Vibrate on key press
walk: normal: Settings › Calls and dialpad › Key tones
walk: normal: Settings › Contact list
walk: normal: Settings › Contact list › Tapping a contact, Opens their page
walk: normal: Settings › Contact list › Use nickname first
walk: normal: Settings › Contact list › Name to show, First name
walk: normal: Settings › Contact list › Import contacts from a file
walk: normal: Settings › Contact list › Merge duplicate contacts
walk: normal: Settings › Contact list › Show private contacts
walk: normal: Settings › Contact list › Start names with surname
walk: normal: Settings › Contact list › Format phone numbers
walk: normal: Settings › Contact list › Only contacts with numbers
walk: normal: Settings › Contact list › Show contact photos
walk: normal: Settings › Contact list › Show numbers in the list
=== shard 12 of 5
screenshots allowed (shared_prefs/Prefs.xml)
```
