# screens-talk-0258-messages: failure

- commit: 98a8ba94abb3dac940982d26ddc91e4616c229d1
- ref: talk-0258
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/53241815944
- pictures: in the run's downloads (14 days)
- time: 2027-01-02T06:42:38Z

## Errors
```
PROBLEM: normal: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 040.png)
walk: normal: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,
walk: normal: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,
PROBLEM: normal: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 041.png)
walk: normal: Settings › Texts › Archived conversations
walk: normal: Settings › Texts › Scheduled texts
walk: normal: Settings › Texts › Group names
walk: normal: Settings › Texts › Keep chats archived
--
Every problem found (2, each printed as PROBLEM when found):
  1. normal: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 040.png)
  2. normal: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 041.png)
=== shard 2 of 4
    Building x86_64 (x86_64-linux-android)
```
## End of the log
```
> Task :app:parseTalkDebugLocalResources
> Task :app:generateTalkDebugRFile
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798860900517.json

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
walk: normal: Settings › Blocking and scams
walk: normal: Settings › Blocking and scams › Blocked numbers
walk: normal: Settings › Blocking and scams › Import blocked numbers
walk: normal: Settings › Blocking and scams › Blocked words
walk: normal: Settings › Blocking and scams › Blocked words › Block
walk: normal: Settings › Blocking and scams › Block by prefix and country
walk: normal: Settings › Blocking and scams › Block by prefix and country › More options
walk: normal: Settings › Blocking and scams › Block by prefix and country › Block
walk: normal: Settings › Blocking and scams › Block numbers not in contacts
walk: normal: Settings › Blocking and scams › Block hidden numbers
walk: normal: Settings › Blocking and scams › Check calls and texts for scams
walk: normal: Settings › Blocking and scams › Send scam numbers to voicemail
walk: normal: Settings › Language and region
walk: normal: Settings › Language and region › Language, English
walk: normal: Settings › Language and region › Region, As the phone: Australia
walk: normal: Settings › Help
walk: normal: Settings › Help › How do I make Talk my phone and texting app?
walk: normal: Settings › Help › Where are my calls, texts and contacts?
walk: normal: Settings › Help › How does the scam check work?
walk: normal: Settings › Help › Is it really free? What's the catch?
walk: normal: Settings › Help › Do I need a server or an account?
walk: normal: Settings › Help › How do I keep my things safe?
walk: normal: Settings › Help › How do I get updates?
walk: normal: Settings › Help › More help on the web
walk: normal: Settings › About
walk: normal: Settings › About › App version, 0.25.7
walk: normal: Settings › About › Core version, 0.35.3
walk: normal: Settings › About › Made by, Plenty Software
walk: normal: Settings › About › What's new
looks at the screen: 1019; shard 4 of 4 walked 5 of the 22 top-level Settings rows it saw
39 screenshots, 0 problems: out/report.md
```
