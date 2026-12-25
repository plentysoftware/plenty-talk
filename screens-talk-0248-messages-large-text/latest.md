# screens-talk-0248-messages-large-text: failure

- commit: a17cd4fdb4d28787e4d0aff76064fea0e6ebe91e
- ref: talk-0248
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51777782974
- pictures: in the run's downloads (14 days)
- time: 2026-12-25T13:25:24Z

## Errors
```
PROBLEM: large-text: Settings › Messages › Quick replies › Move down: seen, never walked (in sight at the page's end, held back: under On my way, (android.widget.Button, [16,342][320,418])) (picture 057.png)
looks at the screen: 1139; shard 1 of 3 walked 7 of the 20 top-level Settings rows it saw
57 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. large-text: Settings › Messages › Quick replies › Move down: seen, never walked (in sight at the page's end, held back: under On my way, (android.widget.Button, [16,342][320,418])) (picture 057.png)
=== shard 2 of 3
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798198669087.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 45s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: large-text: Settings › Your data
walk: large-text: Settings › Your data › Choose what to export
walk: large-text: Settings › Your data › Choose what to import
walk: large-text: Settings › Your data › Transfer between devices
walk: large-text: Settings › Your data › Transfer between devices › Save to a folder
walk: large-text: Settings › Your data › Transfer between devices › Share
walk: large-text: Settings › Your data › Transfer between devices › Send to a device nearby
walk: large-text: Settings › Your data › Transfer between devices › From a file
walk: large-text: Settings › Your data › What's stored
walk: large-text: Settings › Tabs
walk: large-text: Settings › Tabs › Show the Messages tab
walk: large-text: Settings › Tabs › Show the Contacts tab
walk: large-text: Settings › Tabs › Open on, The tab used last
walk: large-text: Settings › Blocking and scams
walk: large-text: Settings › Blocking and scams › Blocked numbers
walk: large-text: Settings › Blocking and scams › Import blocked numbers
walk: large-text: Settings › Blocking and scams › Blocked words
walk: large-text: Settings › Blocking and scams › Blocked words › Block
walk: large-text: Settings › Blocking and scams › Block numbers not in contacts
walk: large-text: Settings › Blocking and scams › Block hidden numbers
walk: large-text: Settings › Blocking and scams › Check calls and texts for scams
walk: large-text: Settings › Blocking and scams › Send scam numbers to voicemail
walk: large-text: Settings › Permissions
walk: large-text: Settings › Permissions › Contacts, Not allowed
walk: large-text: Settings › Permissions › Texts, Not allowed
walk: large-text: Settings › Permissions › Notifications, Allowed
walk: large-text: Settings › Permissions › App permissions
walk: large-text: Settings › Language and region
walk: large-text: Settings › Language and region › Language, English
walk: large-text: Settings › Language and region › Region, As the phone: Australia
walk: large-text: Settings › Help
walk: large-text: Settings › Help › How do I make Talk my phone and texting app?
walk: large-text: Settings › Help › Where are my calls, texts and contacts?
walk: large-text: Settings › Help › How does the scam check work?
walk: large-text: Settings › Help › Is it really free? What's the catch?
walk: large-text: Settings › Help › Do I need a server or an account?
walk: large-text: Settings › Help › How do I get updates?
walk: large-text: Settings › Help › How do I keep my things safe?
walk: large-text: Settings › Help › More help on the web
looks at the screen: 973; shard 3 of 3 walked 6 of the 20 top-level Settings rows it saw
37 screenshots, 0 problems: out/report.md
```
