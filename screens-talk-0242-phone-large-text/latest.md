# screens-talk-0242-phone-large-text: failure

- commit: 219d88fccd596b86cb30c9b4533c5a2518652a80
- ref: talk-0242
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51360651833
- pictures: in the run's downloads (14 days)
- time: 2026-12-23T15:42:28Z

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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798037921445.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 2m 13s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: large-text: Settings › Plenty Connect
walk: large-text: Settings › Plenty Connect › Join Plenty Connect
walk: large-text: Settings › Backups
walk: large-text: Settings › Backups › Backup folder, Not chosen
walk: large-text: Settings › Backups › How often, Off
walk: large-text: Settings › Backups › Keep, The newest 7
walk: large-text: Settings › Backups › Password for backups
walk: large-text: Settings › Backups › OK
walk: large-text: Settings › Backups › Back up now, Never
walk: large-text: Settings › Calls and dialpad
walk: large-text: Settings › Calls and dialpad › Show "Needs you"
walk: large-text: Settings › Calls and dialpad › Group calls from the same person
walk: large-text: Settings › Calls and dialpad › Ask before calling
walk: large-text: Settings › Calls and dialpad › Turn the screen off at your ear
walk: large-text: Settings › Calls and dialpad › Tap to answer
walk: large-text: Settings › Calls and dialpad › Incoming calls full screen
walk: large-text: Settings › Calls and dialpad › Speed dial
walk: large-text: Settings › Calls and dialpad › Speed dial › Set
walk: large-text: Settings › Calls and dialpad › Speed dial › 2, Not set
walk: large-text: Settings › Calls and dialpad › Speed dial › 3, Not set
walk: large-text: Settings › Calls and dialpad › Speed dial › 4, Not set
walk: large-text: Settings › Calls and dialpad › Speed dial › 5, Not set
walk: large-text: Settings › Calls and dialpad › Speed dial › 6, Not set
walk: large-text: Settings › Calls and dialpad › Speed dial › 7, Not set
walk: large-text: Settings › Calls and dialpad › Speed dial › 8, Not set
walk: large-text: Settings › Calls and dialpad › Speed dial › 9, Not set
walk: large-text: Settings › Calls and dialpad › Open the dialpad when the app opens
walk: large-text: Settings › Calls and dialpad › Hide dialpad numbers
walk: large-text: Settings › Calls and dialpad › Vibrate on key press
walk: large-text: Settings › Calls and dialpad › Key tones
walk: large-text: Settings › Blocking and scams
walk: large-text: Settings › Blocking and scams › Blocked numbers
walk: large-text: Settings › Blocking and scams › Import blocked numbers
walk: large-text: Settings › Blocking and scams › Block numbers not in contacts
walk: large-text: Settings › Blocking and scams › Block hidden numbers
walk: large-text: Settings › Blocking and scams › Silence unknown callers
walk: large-text: Settings › Blocking and scams › Check calls and texts for scams
walk: large-text: Settings › Blocking and scams › Send scam numbers to voicemail
walk: large-text: Settings › Permissions
walk: large-text: Settings › Permissions › Contacts, Not allowed
walk: large-text: Settings › Permissions › Phone, Not allowed
walk: large-text: Settings › Permissions › Notifications, Allowed
walk: large-text: Settings › Permissions › Nearby devices, Not allowed
walk: large-text: Settings › Permissions › App permissions
walk: large-text: Settings › Language and region
walk: large-text: Settings › Language and region › Language, English
walk: large-text: Settings › Language and region › Region, As the phone: Australia
walk: large-text: Settings › Help
walk: large-text: Settings › Help › How do I make Talk my phone and texting app?
walk: large-text: Settings › Help › Where are my calls, texts and contacts?
walk: large-text: Settings › Help › How does the scam check work?
walk: large-text: Settings › Help › Why can't I play my voicemail here?
walk: large-text: Settings › Help › How do I keep my things safe?
walk: large-text: Settings › Help › Is it really free? What's the catch?
walk: large-text: Settings › Help › Do I need a server or an account?
walk: large-text: Settings › Help › How do I get updates?
walk: large-text: Settings › Help › More help on the web
```
