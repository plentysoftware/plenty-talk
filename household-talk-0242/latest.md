# household-talk-0242: cancelled

- commit: 11fc8c71e56fa06c3bd9cea6c1fe6ac5b902b95a
- ref: talk-0242
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51243467543
- time: 2026-12-23T04:40:51Z

## Errors
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797999137616.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 48s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Plenty Connect
walk: normal: Settings › Plenty Connect › Sync now
walk: normal: Settings › Plenty Connect › Sync in the background, Every 15 minutes
walk: normal: Settings › Plenty Connect › Everything this phone sends to the server and gets back is encrypted with the server's own key, which came in the QR code. Each request is also signed with this phone's key, so no one else can pretend to be it.
walk: normal: Settings › Plenty Connect › Contacts
walk: normal: Settings › Plenty Connect › Texts
walk: normal: Settings › Other ways to sync
walk: normal: Settings › Other ways to sync › Sync with another device, Off
walk: normal: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: normal: Settings › Other ways to sync › Sync through a folder, Off
walk: normal: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: normal: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: normal: Settings › Your data
walk: normal: Settings › Your data › Choose what to export
walk: normal: Settings › Your data › Choose what to import
walk: normal: Settings › Your data › Transfer between devices
walk: normal: Settings › Your data › Transfer between devices › Save to a folder
walk: normal: Settings › Your data › Transfer between devices › Share
walk: normal: Settings › Your data › Transfer between devices › Send to a device nearby
walk: normal: Settings › Your data › Transfer between devices › From a file
walk: normal: Settings › Your data › What's stored
walk: normal: Settings › Backups
walk: normal: Settings › Backups › Backup folder, Not chosen
walk: normal: Settings › Backups › How often, Off
walk: normal: Settings › Backups › Keep, The newest 7
walk: normal: Settings › Backups › Password for backups
walk: normal: Settings › Backups › Back up now, Never
walk: normal: Settings › Recycle bin
walk: normal: Settings › Recycle bin › Use the recycle bin
walk: normal: Settings › Tabs
walk: normal: Settings › Tabs › Show the Calls tab
walk: normal: Settings › Tabs › Show the Messages tab
walk: normal: Settings › Tabs › Show the Contacts tab
walk: normal: Settings › Tabs › Open on, The tab used last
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
```
