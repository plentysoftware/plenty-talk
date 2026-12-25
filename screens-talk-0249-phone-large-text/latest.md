# screens-talk-0249-phone-large-text: failure

- commit: 7d44ee88605f99aeb8ea3d40c9e81e30c97153e7
- ref: talk-0249
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51856348569
- pictures: in the run's downloads (14 days)
- time: 2026-12-25T23:59:45Z

## Errors
```
PROBLEM: large-text: large-text: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 023.png)
walk: large-text: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: large-text: Settings › Contacts › People to check in on
walk: large-text: Settings › Contacts › Birthdays in Plenty Calendar
walk: large-text: Settings › Contacts › Find duplicates
--
Every problem found (1, each printed as PROBLEM when found):
  1. large-text: large-text: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 023.png)
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798237340449.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 48s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: large-text: Settings › Plenty Connect
walk: large-text: Settings › Plenty Connect › Join Plenty Connect
walk: large-text: Settings › Contacts
walk: large-text: Settings › Contacts › Tapping a contact, Opens their page
walk: large-text: Settings › Contacts › Use nickname first
walk: large-text: Settings › Contacts › Name to show, First name
walk: large-text: Settings › Contacts › Import contacts from a file
walk: large-text: Settings › Contacts › Merge duplicate contacts
walk: large-text: Settings › Contacts › Show private contacts
walk: large-text: Settings › Contacts › Start names with surname
walk: large-text: Settings › Contacts › Format phone numbers
walk: large-text: Settings › Contacts › Only contacts with numbers
walk: large-text: Settings › Contacts › Show contact photos
walk: large-text: Settings › Contacts › Show numbers in the list
walk: large-text: Settings › Contacts › Emergency contacts
PROBLEM: large-text: large-text: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 023.png)
walk: large-text: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: large-text: Settings › Contacts › People to check in on
walk: large-text: Settings › Contacts › Birthdays in Plenty Calendar
walk: large-text: Settings › Contacts › Find duplicates
walk: large-text: Settings › Notifications
walk: large-text: Settings › Notifications › Notification settings
walk: large-text: Settings › Permissions
walk: large-text: Settings › Permissions › Contacts, Not allowed
walk: large-text: Settings › Permissions › Phone, Not allowed
walk: large-text: Settings › Permissions › Notifications, Allowed
walk: large-text: Settings › Permissions › Nearby devices, Not allowed
walk: large-text: Settings › Permissions › App permissions
walk: large-text: Settings › Format
walk: large-text: Settings › Format › Date format, Region default: 25/12/2026
walk: large-text: Settings › Format › Time format, Region default: 12-hour
walk: large-text: Settings › About
walk: large-text: Settings › About › App version, 0.24.9
walk: large-text: Settings › About › Core version, 0.34.8
walk: large-text: Settings › About › Made by, Plenty Software
walk: large-text: Settings › About › What's new
walk: large-text: Settings › About › Privacy
walk: large-text: Settings › About › Privacy
looks at the screen: 1093; shard 3 of 3 walked 6 of the 21 top-level Settings rows it saw
34 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. large-text: large-text: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 023.png)
```
