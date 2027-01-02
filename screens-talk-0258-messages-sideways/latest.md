# screens-talk-0258-messages-sideways: failure

- commit: 98a8ba94abb3dac940982d26ddc91e4616c229d1
- ref: talk-0258
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/53241815944
- pictures: in the run's downloads (14 days)
- time: 2027-01-02T06:43:18Z

## Errors
```
PROBLEM: sideways: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 038.png)
walk: sideways: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,
walk: sideways: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,
PROBLEM: sideways: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 039.png)
walk: sideways: Settings › Texts › Archived conversations
walk: sideways: Settings › Texts › Scheduled texts
walk: sideways: Settings › Texts › Group names
walk: sideways: Settings › Texts › Keep chats archived
--
Every problem found (2, each printed as PROBLEM when found):
  1. sideways: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 038.png)
  2. sideways: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 039.png)
=== shard 4 of 5
    Building x86_64 (x86_64-linux-android)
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
walk: sideways: Settings › Plenty Connect
walk: sideways: Settings › Plenty Connect › Join Plenty Connect
walk: sideways: Settings › Contact list
walk: sideways: Settings › Contact list › Tapping a contact, Opens their page
walk: sideways: Settings › Contact list › Use nickname first
walk: sideways: Settings › Contact list › Name to show, First name
walk: sideways: Settings › Contact list › Also keep them in your phone's contacts list. Lets car kits, watches and other apps see your Plenty Connect contacts
walk: sideways: Settings › Contact list › Also keep them in your phone's contacts list
walk: sideways: Settings › Contact list › Import contacts from a file
walk: sideways: Settings › Contact list › Scan a business card or sign
walk: sideways: Settings › Contact list › Download what scanning needs on Wi-Fi only
walk: sideways: Settings › Contact list › Merge duplicate contacts
walk: sideways: Settings › Contact list › My card
walk: sideways: Settings › Contact list › Start names with surname
walk: sideways: Settings › Contact list › Format phone numbers
walk: sideways: Settings › Contact list › Only contacts with numbers
walk: sideways: Settings › Contact list › Show contact photos
walk: sideways: Settings › Contact list › Show numbers in the list
walk: sideways: Settings › Contact list › Remind me about important dates
walk: sideways: Settings › Contact list › A week before
walk: sideways: Settings › Contact list › On the day
walk: sideways: Settings › Contact list › At, 9:00 am
walk: sideways: Settings › Contact list › Gift ideas
walk: sideways: Settings › Contact list › Remind me for, Favourites and family
walk: sideways: Settings › Contact list › Emergency contacts
walk: sideways: Settings › Contact list › Emergency contacts › Emergency information on your phone
walk: sideways: Settings › Contact list › People to check in on
walk: sideways: Settings › Contact list › Birthdays in Plenty Calendar
walk: sideways: Settings › Contact list › Find duplicates
walk: sideways: Settings › Contact list › Tidy up
walk: sideways: Settings › Contact list › Tidy up › More options
walk: sideways: Settings › Contact list › Suggest at the top of Contacts
walk: sideways: Settings › About
walk: sideways: Settings › About › App version, 0.25.7
walk: sideways: Settings › About › Core version, 0.35.3
walk: sideways: Settings › About › Made by, Plenty Software
walk: sideways: Settings › About › What's new
looks at the screen: 1350; shard 5 of 5 walked 3 of the 22 top-level Settings rows it saw
42 screenshots, 0 problems: out/report.md
```
