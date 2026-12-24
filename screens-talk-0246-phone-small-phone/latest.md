# screens-talk-0246-phone-small-phone: failure

- commit: 2156bb7637fa33e4e11febb5add6c2b8bdb895c6
- ref: talk-0246
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51598442632
- pictures: in the run's downloads (14 days)
- time: 2026-12-24T14:32:47Z

## Errors
```
PROBLEM: small-phone: Settings › Your data › Select all: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 016.png)
walk: small-phone: Settings › Your data › Select none
walk: small-phone: Settings › Your data › Export
walk: small-phone: Settings › Your data › Choose what to import
walk: small-phone: Settings › Your data › Transfer between devices
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798120781558.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 38s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: small-phone: Settings › Plenty Connect
walk: small-phone: Settings › Plenty Connect › Join Plenty Connect
walk: small-phone: Settings › Your data
walk: small-phone: Settings › Your data › Choose what to export
walk: small-phone: Settings › Your data › Contacts. All 0
walk: small-phone: Settings › Your data › Contacts. None
walk: small-phone: Settings › Your data › Open Contacts
walk: small-phone: Settings › Your data › Select all
walk: small-phone: Settings › Your data › Select all
PROBLEM: small-phone: Settings › Your data › Select all: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 016.png)
walk: small-phone: Settings › Your data › Select none
walk: small-phone: Settings › Your data › Export
walk: small-phone: Settings › Your data › Choose what to import
walk: small-phone: Settings › Your data › Transfer between devices
walk: small-phone: Settings › Your data › Transfer between devices › Save to a folder
walk: small-phone: Settings › Your data › Transfer between devices › Share
walk: small-phone: Settings › Your data › Transfer between devices › Send to a device nearby
walk: small-phone: Settings › Your data › Transfer between devices › From a file
walk: small-phone: Settings › Your data › What's stored
walk: small-phone: Settings › Recycle bin
walk: small-phone: Settings › Recycle bin › Use the recycle bin
walk: small-phone: Settings › Calls and dialpad
walk: small-phone: Settings › Calls and dialpad › Show "Needs you"
walk: small-phone: Settings › Calls and dialpad › Group calls from the same person
walk: small-phone: Settings › Calls and dialpad › Ask before calling
walk: small-phone: Settings › Calls and dialpad › Turn the screen off at your ear
walk: small-phone: Settings › Calls and dialpad › Tap to answer
walk: small-phone: Settings › Calls and dialpad › Incoming calls full screen
walk: small-phone: Settings › Calls and dialpad › Speed dial
walk: small-phone: Settings › Calls and dialpad › Speed dial › Set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 2, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 3, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 4, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 5, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 6, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 7, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 8, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 9, Not set
walk: small-phone: Settings › Calls and dialpad › Open the dialpad when the app opens
walk: small-phone: Settings › Calls and dialpad › Hide dialpad numbers
walk: small-phone: Settings › Calls and dialpad › Vibrate on key press
walk: small-phone: Settings › Calls and dialpad › Key tones
walk: small-phone: Settings › Contacts
walk: small-phone: Settings › Contacts › Tapping a contact, Opens their page
walk: small-phone: Settings › Contacts › Use nickname first
walk: small-phone: Settings › Contacts › Name to show, First name
walk: small-phone: Settings › Contacts › Import contacts from a file
```
