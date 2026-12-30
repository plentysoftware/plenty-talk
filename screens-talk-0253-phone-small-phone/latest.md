# screens-talk-0253-phone-small-phone: success

- commit: f7375957784f936245261765972d10c80f69d6f5
- ref: talk-0253
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52634929288
- pictures: in the run's downloads (14 days)
- time: 2026-12-30T02:43:20Z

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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798586826452.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 38s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: small-phone: Settings › Other ways to sync
walk: small-phone: Settings › Other ways to sync › Sync with another device, Off
walk: small-phone: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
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
walk: small-phone: Settings › Blocking and scams
walk: small-phone: Settings › Blocking and scams › Blocked numbers
walk: small-phone: Settings › Blocking and scams › Import blocked numbers
walk: small-phone: Settings › Blocking and scams › Block numbers not in contacts
walk: small-phone: Settings › Blocking and scams › Block hidden numbers
walk: small-phone: Settings › Blocking and scams › Silence unknown callers
walk: small-phone: Settings › Blocking and scams › Check calls and texts for scams
walk: small-phone: Settings › Blocking and scams › Send scam numbers to voicemail
walk: small-phone: Settings › Permissions
walk: small-phone: Settings › Permissions › Contacts, Not allowed
walk: small-phone: Settings › Permissions › Phone, Not allowed
walk: small-phone: Settings › Permissions › Notifications, Allowed
walk: small-phone: Settings › Permissions › Nearby devices, Not allowed
walk: small-phone: Settings › Permissions › App permissions
walk: small-phone: Settings › Language and region
walk: small-phone: Settings › Language and region › Language, English
walk: small-phone: Settings › Language and region › Region, As the phone: Australia
walk: small-phone: Settings › Help
walk: small-phone: Settings › Help › How do I make Talk my phone and texting app?
walk: small-phone: Settings › Help › Where are my calls, texts and contacts?
walk: small-phone: Settings › Help › How does the scam check work?
walk: small-phone: Settings › Help › Why can't I play my voicemail here?
walk: small-phone: Settings › Help › Is it really free? What's the catch?
walk: small-phone: Settings › Help › Do I need a server or an account?
walk: small-phone: Settings › Help › How do I keep my things safe?
walk: small-phone: Settings › Help › How do I get updates?
walk: small-phone: Settings › Help › More help on the web
walk: small-phone: Settings › Plenty Software
looks at the screen: 1098; shard 4 of 4 walked 7 of the 21 top-level Settings rows it saw
54 screenshots, 0 problems: out/report.md
```
