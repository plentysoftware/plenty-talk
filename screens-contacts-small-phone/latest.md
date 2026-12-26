# screens-contacts-small-phone: failure

- commit: 7cd0fa82f32f746c6ddb82718f4a4d217527b5c9
- ref: main
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51931711731
- pictures: in the run's downloads (14 days)
- time: 2026-12-26T10:49:20Z

## Errors
```
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798279774433.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 55s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: small-phone: Settings › Plenty Connect
walk: small-phone: Settings › Plenty Connect › Join Plenty Connect
walk: small-phone: Settings › Your data
walk: small-phone: Settings › Your data › Choose what to export
walk: small-phone: Settings › Your data › Choose what to import
walk: small-phone: Settings › Your data › Transfer between devices
walk: small-phone: Settings › Your data › Transfer between devices › Save to a folder
walk: small-phone: Settings › Your data › Transfer between devices › Share
walk: small-phone: Settings › Your data › Transfer between devices › Send to a device nearby
walk: small-phone: Settings › Your data › Transfer between devices › From a file
walk: small-phone: Settings › Your data › What's stored
walk: small-phone: Settings › Backups
walk: small-phone: Settings › Backups › Backup folder, Not chosen
walk: small-phone: Settings › Backups › How often, Off
walk: small-phone: Settings › Backups › Keep, The newest 7
walk: small-phone: Settings › Backups › Password for backups
walk: small-phone: Settings › Backups › Back up now, Never
walk: small-phone: Settings › Recycle bin
walk: small-phone: Settings › Recycle bin › Use the recycle bin
walk: small-phone: Settings › Accounts
walk: small-phone: Settings › Accounts › This phone, 0 shown
walk: small-phone: Settings › Accounts › This phone, Hidden
walk: small-phone: Settings › Accounts › New contacts go to, This phone
walk: small-phone: Settings › Accessibility
walk: small-phone: Settings › Accessibility › Text size, Normal
walk: small-phone: Settings › Accessibility › Bold text. Heavier letters everywhere, easier to read.
walk: small-phone: Settings › Accessibility › Bold text
walk: small-phone: Settings › Accessibility › High contrast
walk: small-phone: Settings › Accessibility › Easier reading spacing. More space between letters and lines. Can help with dyslexia.
walk: small-phone: Settings › Accessibility › Easier reading spacing
walk: small-phone: Settings › Accessibility › Show ticks on switches
walk: small-phone: Settings › Accessibility › Bigger buttons. Every button, tab and row at least finger-sized.
walk: small-phone: Settings › Accessibility › Bigger buttons
walk: small-phone: Settings › Accessibility › No swiping. Nothing happens by swiping; use the buttons instead.
walk: small-phone: Settings › Accessibility › No swiping
walk: small-phone: Settings › Accessibility › Less motion
walk: small-phone: Settings › Accessibility › Messages stay longer. Short messages at the bottom of the screen stay longer.
walk: small-phone: Settings › Accessibility › Messages stay longer
walk: small-phone: Settings › Accessibility › Phone's accessibility settings
walk: small-phone: Settings › Format
walk: small-phone: Settings › Format › Date format, Region default: 26/12/2026
walk: small-phone: Settings › Format › Time format, Region default: 12-hour
walk: small-phone: Settings › Privacy and security
walk: small-phone: Settings › Privacy and security › App lock, Off
walk: small-phone: Settings › Privacy and security › Hide from screenshots
walk: small-phone: Settings › Help
walk: small-phone: Settings › Help › How do I make Talk my phone and texting app?
walk: small-phone: Settings › Help › Where are my calls, texts and contacts?
walk: small-phone: Settings › Help › Is it really free? What's the catch?
walk: small-phone: Settings › Help › Do I need a server or an account?
walk: small-phone: Settings › Help › How do I keep my things safe?
walk: small-phone: Settings › Help › How do I get updates?
walk: small-phone: Settings › Help › More help on the web
```
