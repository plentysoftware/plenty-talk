# screens-talk-0250-phone-tablet: success

- commit: 5cf3d2dd15c63aa715b36697870e8c2bbbda7ae2
- ref: talk-0250
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52125186056
- pictures: in the run's downloads (14 days)
- time: 2026-12-27T15:29:17Z

## Errors
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798383079903.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 33s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: tablet: Settings › Backups
walk: tablet: Settings › Backups › Backup folder, Not chosen
walk: tablet: Settings › Backups › How often, Off
walk: tablet: Settings › Backups › Keep, The newest 7
walk: tablet: Settings › Backups › Password for backups
walk: tablet: Settings › Backups › Back up now, Never
walk: tablet: Settings › Tabs
walk: tablet: Settings › Tabs › Show the Calls tab
walk: tablet: Settings › Tabs › Show the Contacts tab
walk: tablet: Settings › Tabs › Open on, The tab used last
walk: tablet: Settings › Blocking and scams
walk: tablet: Settings › Blocking and scams › Blocked numbers
walk: tablet: Settings › Blocking and scams › Import blocked numbers
walk: tablet: Settings › Blocking and scams › Block numbers not in contacts
walk: tablet: Settings › Blocking and scams › Block hidden numbers
walk: tablet: Settings › Blocking and scams › Silence unknown callers
walk: tablet: Settings › Blocking and scams › Check calls and texts for scams
walk: tablet: Settings › Blocking and scams › Send scam numbers to voicemail
walk: tablet: Settings › Accessibility
walk: tablet: Settings › Accessibility › Text size, Normal
walk: tablet: Settings › Accessibility › Bold text. Heavier letters everywhere, easier to read.
walk: tablet: Settings › Accessibility › Bold text
walk: tablet: Settings › Accessibility › High contrast
walk: tablet: Settings › Accessibility › Easier reading spacing. More space between letters and lines. Can help with dyslexia.
walk: tablet: Settings › Accessibility › Easier reading spacing
walk: tablet: Settings › Accessibility › Show ticks on switches
walk: tablet: Settings › Accessibility › Bigger buttons. Every button, tab and row at least finger-sized.
walk: tablet: Settings › Accessibility › Bigger buttons
walk: tablet: Settings › Accessibility › No swiping. Nothing happens by swiping; use the buttons instead.
walk: tablet: Settings › Accessibility › No swiping
walk: tablet: Settings › Accessibility › Less motion
walk: tablet: Settings › Accessibility › Messages stay longer. Short messages at the bottom of the screen stay longer.
walk: tablet: Settings › Accessibility › Messages stay longer
walk: tablet: Settings › Accessibility › Phone's accessibility settings
walk: tablet: Settings › Language and region
walk: tablet: Settings › Language and region › Language, English
walk: tablet: Settings › Language and region › Region, As the phone: Australia
looks at the screen: 664; shard 4 of 4 walked 5 of the 21 top-level Settings rows it saw
41 screenshots, 0 problems: out/report.md
```
