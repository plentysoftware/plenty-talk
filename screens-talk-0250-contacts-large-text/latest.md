# screens-talk-0250-contacts-large-text: failure

- commit: e16000d816d785760dd28ea17af21f6331975648
- ref: talk-0250
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52103574802
- pictures: in the run's downloads (14 days)
- time: 2026-12-27T13:25:30Z

## Errors
```
PROBLEM: large-text: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 028.png)
looks at the screen: 863; shard 3 of 4 walked 5 of the 18 top-level Settings rows it saw
28 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. large-text: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 028.png)
=== shard 4 of 4
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
--
PROBLEM: large-text: Back from Emergency contacts came to Contacts again (Emergency contacts › Contacts › Settings › Contacts): Back only ever goes up a page (the Back rule, Plenty Core 0.34.7) (picture 041.png)
looks at the screen: 907; shard 4 of 4 walked 5 of the 18 top-level Settings rows it saw
41 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. large-text: Back from Emergency contacts came to Contacts again (Emergency contacts › Contacts › Settings › Contacts): Back only ever goes up a page (the Back rule, Plenty Core 0.34.7) (picture 041.png)
```
## End of the log
```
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
walk: large-text: Settings › Recycle bin
walk: large-text: Settings › Recycle bin › More options
walk: large-text: Settings › Recycle bin › Use the recycle bin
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
walk: large-text: Settings › Contacts › Emergency contacts › Emergency information on your phone
walk: large-text: Settings › Contacts › People to check in on
walk: large-text: Settings › Contacts › Birthdays in Plenty Calendar
walk: large-text: Settings › Contacts › Find duplicates
walk: large-text: Settings › Notifications
walk: large-text: Settings › Notifications › Notification settings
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
walk: large-text: Settings › Plenty Software
PROBLEM: large-text: Back from Emergency contacts came to Contacts again (Emergency contacts › Contacts › Settings › Contacts): Back only ever goes up a page (the Back rule, Plenty Core 0.34.7) (picture 041.png)
looks at the screen: 907; shard 4 of 4 walked 5 of the 18 top-level Settings rows it saw
41 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. large-text: Back from Emergency contacts came to Contacts again (Emergency contacts › Contacts › Settings › Contacts): Back only ever goes up a page (the Back rule, Plenty Core 0.34.7) (picture 041.png)
```
