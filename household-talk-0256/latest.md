# household-talk-0256: failure

- commit: 6040981bb1357fa139f17d5210eb29ae11e9bada
- ref: talk-0256
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52886597245
- time: 2026-12-31T02:46:32Z

## Errors
```
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1798684604103.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 2m 32s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
=== shard 1 of 5
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Permissions
=== shard 2 of 5
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Your data
walk: normal: Settings › Your data › Choose what to export
walk: normal: Settings › Your data › Choose what to import
walk: normal: Settings › Your data › Transfer between devices
=== shard 3 of 5
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Use settings from a file
=== shard 4 of 5
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Other ways to sync
walk: normal: Settings › Other ways to sync › Sync with another device, Off
walk: normal: Settings › Other ways to sync › Sync with another device, Off › Pair a device
=== shard 5 of 5
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Recycle bin
walk: normal: Settings › Recycle bin › More options
walk: normal: Settings › Recycle bin › Use the recycle bin
=== shard 6 of 5
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Tabs
walk: normal: Settings › Tabs › Show the Calls tab
walk: normal: Settings › Tabs › Show the Messages tab
walk: normal: Settings › Tabs › Show the Contacts tab
=== shard 7 of 5
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Calls and dialpad
walk: normal: Settings › Calls and dialpad › Show "Needs you"
walk: normal: Settings › Calls and dialpad › Group calls from the same person
walk: normal: Settings › Calls and dialpad › Ask before calling
=== shard 8 of 5
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Plenty Connect
walk: normal: Settings › Plenty Connect › Sync now
walk: normal: Settings › Plenty Connect › Sync in the background, Every 15 minutes
walk: normal: Settings › Plenty Connect › Instant sync
walk: normal: Settings › Plenty Connect › Only on Wi-Fi
walk: normal: Settings › Plenty Connect › Only while charging
=== shard 9 of 5
screenshots allowed (shared_prefs/Prefs.xml)
=== shard 10 of 5
screenshots allowed (shared_prefs/Prefs.xml)
=== shard 11 of 5
screenshots allowed (shared_prefs/Prefs.xml)
=== shard 12 of 5
screenshots allowed (shared_prefs/Prefs.xml)
```
