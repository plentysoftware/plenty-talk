# screens-talk-0256-phone-tablet: success

- commit: 0faf35a46960f37f419b3c44d72d809cad7830ca
- ref: talk-0256
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52945905942
- pictures: in the run's downloads (14 days)
- time: 2026-12-31T13:32:47Z

## Errors
```
```
## End of the log
```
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
Unable to strip the following libraries, packaging them as they are: libc++_shared.so, libocrs.so, libplenty_talk.so, librten.so. Run with --info option to learn more.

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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798712317050.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 35s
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
walk: tablet: Settings › Calls and dialpad
walk: tablet: Settings › Calls and dialpad › Show "Needs you"
walk: tablet: Settings › Calls and dialpad › Group calls from the same person
walk: tablet: Settings › Calls and dialpad › Ask before calling
walk: tablet: Settings › Calls and dialpad › Turn the screen off at your ear
walk: tablet: Settings › Calls and dialpad › Tap to answer
walk: tablet: Settings › Calls and dialpad › Incoming calls full screen
walk: tablet: Settings › Calls and dialpad › Saved phone menus
walk: tablet: Settings › Calls and dialpad › See statistics
walk: tablet: Settings › Calls and dialpad › See statistics › More options
walk: tablet: Settings › Calls and dialpad › Speed dial
walk: tablet: Settings › Calls and dialpad › Speed dial › Set
walk: tablet: Settings › Calls and dialpad › Speed dial › 2, Not set
walk: tablet: Settings › Calls and dialpad › Speed dial › 3, Not set
walk: tablet: Settings › Calls and dialpad › Speed dial › 4, Not set
walk: tablet: Settings › Calls and dialpad › Speed dial › 5, Not set
walk: tablet: Settings › Calls and dialpad › Speed dial › 6, Not set
walk: tablet: Settings › Calls and dialpad › Speed dial › 7, Not set
walk: tablet: Settings › Calls and dialpad › Speed dial › 8, Not set
walk: tablet: Settings › Calls and dialpad › Speed dial › 9, Not set
walk: tablet: Settings › Calls and dialpad › Open the dialpad when the app opens
walk: tablet: Settings › Calls and dialpad › Hide dialpad numbers
walk: tablet: Settings › Calls and dialpad › Vibrate on key press
walk: tablet: Settings › Calls and dialpad › Key tones
walk: tablet: Settings › Blocking and scams
walk: tablet: Settings › Blocking and scams › Blocked numbers
walk: tablet: Settings › Blocking and scams › Import blocked numbers
walk: tablet: Settings › Blocking and scams › Block by prefix and country
walk: tablet: Settings › Blocking and scams › Block by prefix and country › More options
walk: tablet: Settings › Blocking and scams › Block by prefix and country › Block
walk: tablet: Settings › Blocking and scams › Block numbers not in contacts
walk: tablet: Settings › Blocking and scams › Block hidden numbers
walk: tablet: Settings › Blocking and scams › Silence unknown callers
walk: tablet: Settings › Blocking and scams › Check calls and texts for scams
walk: tablet: Settings › Blocking and scams › Send scam numbers to voicemail
walk: tablet: Settings › Use settings from a file
walk: tablet: Settings › Notifications
walk: tablet: Settings › Notifications › Notification settings
looks at the screen: 989; shard 4 of 4 walked 6 of the 23 top-level Settings rows it saw
52 screenshots, 0 problems: out/report.md
```
