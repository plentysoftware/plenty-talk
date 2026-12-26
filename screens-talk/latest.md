# screens-talk: failure

- commit: 7cd0fa82f32f746c6ddb82718f4a4d217527b5c9
- ref: main
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51931711731
- pictures: in the run's downloads (14 days)
- time: 2026-12-26T10:46:51Z

## Errors
```
```
## End of the log
```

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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798279774433.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 55s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Other ways to sync
walk: normal: Settings › Other ways to sync › Sync with another device, Off
walk: normal: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: normal: Settings › Other ways to sync › Sync through a folder, Off
walk: normal: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: normal: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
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
walk: normal: Settings › Calls and dialpad › Open the dialpad when the app opens
walk: normal: Settings › Calls and dialpad › Hide dialpad numbers
walk: normal: Settings › Calls and dialpad › Vibrate on key press
walk: normal: Settings › Calls and dialpad › Key tones
walk: normal: Settings › Messages
walk: normal: Settings › Messages › Show character count
walk: normal: Settings › Messages › Use simple characters
walk: normal: Settings › Messages › Enter key sends
walk: normal: Settings › Messages › Delivery reports
walk: normal: Settings › Messages › Send long texts as picture messages
walk: normal: Settings › Messages › Send group texts as picture messages
walk: normal: Settings › Messages › As big as my carrier allows
walk: normal: Settings › Messages › Message preview, First line
walk: normal: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows)
walk: normal: Settings › Messages › Copy button for codes
walk: normal: Settings › Messages › Tidy away codes after a day
walk: normal: Settings › Messages › Offer quick replies
walk: normal: Settings › Messages › Quick replies
walk: normal: Settings › Messages › Quick replies › Add
walk: normal: Settings › Messages › Quick replies › On my way,
walk: normal: Settings › Messages › Quick replies › Running late, be there soon,
walk: normal: Settings › Messages › Quick replies › Move down
walk: normal: Settings › Messages › Quick replies › Move up
walk: normal: Settings › Messages › Quick replies › Sounds good,
walk: normal: Settings › Messages › Quick replies › Thanks!,
walk: normal: Settings › Messages › Archived conversations
walk: normal: Settings › Messages › Keep chats archived
walk: normal: Settings › Messages › Use the recycle bin
```
