# screens-talk-0250-phone-large-text: failure

- commit: e16000d816d785760dd28ea17af21f6331975648
- ref: talk-0250
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52103574802
- pictures: in the run's downloads (14 days)
- time: 2026-12-27T13:24:51Z

## Errors
```
PROBLEM: large-text: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 030.png)
looks at the screen: 906; shard 2 of 4 walked 6 of the 21 top-level Settings rows it saw
30 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. large-text: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 030.png)
=== shard 3 of 4
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
```
## End of the log
```
> Task :app:compileTalkDebugKotlin NO-SOURCE
> Task :app:javaPreCompileTalkDebug
> Task :app:compileTalkDebugJavaWithJavac
> Task :app:generateTalkDebugAssets UP-TO-DATE
> Task :app:mergeTalkDebugAssets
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798372204364.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 45s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: large-text: Settings › Backups
walk: large-text: Settings › Backups › Backup folder, Not chosen
walk: large-text: Settings › Backups › How often, Off
walk: large-text: Settings › Backups › Keep, The newest 7
walk: large-text: Settings › Backups › Password for backups
walk: large-text: Settings › Backups › Back up now, Never
walk: large-text: Settings › Tabs
walk: large-text: Settings › Tabs › Show the Calls tab
walk: large-text: Settings › Tabs › Show the Contacts tab
walk: large-text: Settings › Tabs › Open on, The tab used last
walk: large-text: Settings › Blocking and scams
walk: large-text: Settings › Blocking and scams › Blocked numbers
walk: large-text: Settings › Blocking and scams › Import blocked numbers
walk: large-text: Settings › Blocking and scams › Block numbers not in contacts
walk: large-text: Settings › Blocking and scams › Block hidden numbers
walk: large-text: Settings › Blocking and scams › Silence unknown callers
walk: large-text: Settings › Blocking and scams › Check calls and texts for scams
walk: large-text: Settings › Blocking and scams › Send scam numbers to voicemail
walk: large-text: Settings › Accessibility
walk: large-text: Settings › Accessibility › Text size, Normal
walk: large-text: Settings › Accessibility › Bold text. Heavier letters everywhere, easier to read.
walk: large-text: Settings › Accessibility › Bold text
walk: large-text: Settings › Accessibility › High contrast
walk: large-text: Settings › Accessibility › Easier reading spacing. More space between letters and lines. Can help with dyslexia.
walk: large-text: Settings › Accessibility › Easier reading spacing
walk: large-text: Settings › Accessibility › Show ticks on switches
walk: large-text: Settings › Accessibility › Bigger buttons. Every button, tab and row at least finger-sized.
walk: large-text: Settings › Accessibility › Bigger buttons
walk: large-text: Settings › Accessibility › No swiping. Nothing happens by swiping; use the buttons instead.
walk: large-text: Settings › Accessibility › No swiping
walk: large-text: Settings › Accessibility › Less motion
walk: large-text: Settings › Accessibility › Messages stay longer. Short messages at the bottom of the screen stay longer.
walk: large-text: Settings › Accessibility › Messages stay longer
walk: large-text: Settings › Accessibility › Phone's accessibility settings
walk: large-text: Settings › Language and region
walk: large-text: Settings › Language and region › Language, English
walk: large-text: Settings › Language and region › Region, As the phone: Australia
looks at the screen: 856; shard 4 of 4 walked 5 of the 21 top-level Settings rows it saw
41 screenshots, 0 problems: out/report.md
```
