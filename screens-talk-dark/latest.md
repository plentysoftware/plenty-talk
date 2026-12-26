# screens-talk-dark: failure

- commit: 7cd0fa82f32f746c6ddb82718f4a4d217527b5c9
- ref: main
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51931711731
- pictures: in the run's downloads (14 days)
- time: 2026-12-26T10:47:40Z

## Errors
```
```
## End of the log
```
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
walk: dark: Settings › Other ways to sync
walk: dark: Settings › Other ways to sync › Sync with another device, Off
walk: dark: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: dark: Settings › Other ways to sync › Sync through a folder, Off
walk: dark: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: dark: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: dark: Settings › Tabs
walk: dark: Settings › Tabs › Show the Calls tab
walk: dark: Settings › Tabs › Show the Messages tab
walk: dark: Settings › Tabs › Show the Contacts tab
walk: dark: Settings › Tabs › Open on, The tab used last
walk: dark: Settings › Calls and dialpad
walk: dark: Settings › Calls and dialpad › Show "Needs you"
walk: dark: Settings › Calls and dialpad › Group calls from the same person
walk: dark: Settings › Calls and dialpad › Ask before calling
walk: dark: Settings › Calls and dialpad › Turn the screen off at your ear
walk: dark: Settings › Calls and dialpad › Tap to answer
walk: dark: Settings › Calls and dialpad › Incoming calls full screen
walk: dark: Settings › Calls and dialpad › Speed dial
walk: dark: Settings › Calls and dialpad › Speed dial › Set
walk: dark: Settings › Calls and dialpad › Speed dial › 2, Not set
walk: dark: Settings › Calls and dialpad › Speed dial › 3, Not set
walk: dark: Settings › Calls and dialpad › Speed dial › 4, Not set
walk: dark: Settings › Calls and dialpad › Speed dial › 5, Not set
walk: dark: Settings › Calls and dialpad › Speed dial › 6, Not set
walk: dark: Settings › Calls and dialpad › Speed dial › 7, Not set
walk: dark: Settings › Calls and dialpad › Speed dial › 8, Not set
walk: dark: Settings › Calls and dialpad › Speed dial › 9, Not set
walk: dark: Settings › Calls and dialpad › Open the dialpad when the app opens
walk: dark: Settings › Calls and dialpad › Hide dialpad numbers
walk: dark: Settings › Calls and dialpad › Vibrate on key press
walk: dark: Settings › Calls and dialpad › Key tones
walk: dark: Settings › Messages
walk: dark: Settings › Messages › Show character count
walk: dark: Settings › Messages › Use simple characters
walk: dark: Settings › Messages › Enter key sends
walk: dark: Settings › Messages › Delivery reports
walk: dark: Settings › Messages › Send long texts as picture messages
walk: dark: Settings › Messages › Send group texts as picture messages
walk: dark: Settings › Messages › As big as my carrier allows
walk: dark: Settings › Messages › Message preview, First line
walk: dark: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows)
walk: dark: Settings › Messages › Copy button for codes
walk: dark: Settings › Messages › Tidy away codes after a day
walk: dark: Settings › Messages › Offer quick replies
walk: dark: Settings › Messages › Quick replies
walk: dark: Settings › Messages › Quick replies › Add
walk: dark: Settings › Messages › Quick replies › On my way,
walk: dark: Settings › Messages › Quick replies › Running late, be there soon,
walk: dark: Settings › Messages › Quick replies › Move down
walk: dark: Settings › Messages › Quick replies › Move up
walk: dark: Settings › Messages › Quick replies › Sounds good,
walk: dark: Settings › Messages › Quick replies › Thanks!,
walk: dark: Settings › Messages › Archived conversations
walk: dark: Settings › Messages › Keep chats archived
walk: dark: Settings › Messages › Use the recycle bin
walk: dark: Settings › Blocking and scams
walk: dark: Settings › Blocking and scams › Blocked numbers
walk: dark: Settings › Blocking and scams › Import blocked numbers
```
