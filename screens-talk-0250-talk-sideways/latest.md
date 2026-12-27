# screens-talk-0250-talk-sideways: failure

- commit: e16000d816d785760dd28ea17af21f6331975648
- ref: talk-0250
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52103574802
- pictures: in the run's downloads (14 days)
- time: 2026-12-27T13:24:43Z

## Errors
```
PROBLEM: sideways: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 055.png)
looks at the screen: 1410; shard 3 of 4 walked 6 of the 22 top-level Settings rows it saw
55 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. sideways: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 055.png)
=== shard 4 of 4
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
```
## End of the log
```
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
walk: sideways: Settings › Recycle bin
walk: sideways: Settings › Recycle bin › More options
walk: sideways: Settings › Recycle bin › Use the recycle bin
walk: sideways: Settings › Tabs
walk: sideways: Settings › Tabs › Show the Calls tab
walk: sideways: Settings › Tabs › Show the Messages tab
walk: sideways: Settings › Tabs › Show the Contacts tab
walk: sideways: Settings › Tabs › Open on, The tab used last
walk: sideways: Settings › Contacts
walk: sideways: Settings › Contacts › Tapping a contact, Opens their page
walk: sideways: Settings › Contacts › Use nickname first
walk: sideways: Settings › Contacts › Name to show, First name
walk: sideways: Settings › Contacts › Import contacts from a file
walk: sideways: Settings › Contacts › Merge duplicate contacts
walk: sideways: Settings › Contacts › Show private contacts
walk: sideways: Settings › Contacts › Start names with surname
walk: sideways: Settings › Contacts › Format phone numbers
walk: sideways: Settings › Contacts › Only contacts with numbers
walk: sideways: Settings › Contacts › Show contact photos
walk: sideways: Settings › Contacts › Show numbers in the list
walk: sideways: Settings › Contacts › Emergency contacts
walk: sideways: Settings › Contacts › Emergency contacts › Emergency information on your phone
walk: sideways: Settings › Contacts › People to check in on
walk: sideways: Settings › Contacts › Birthdays in Plenty Calendar
walk: sideways: Settings › Contacts › Find duplicates
walk: sideways: Settings › Notifications
walk: sideways: Settings › Notifications › Sounds for people and groups
walk: sideways: Settings › Notifications › Muted conversations
walk: sideways: Settings › Notifications › Notification settings
walk: sideways: Settings › Accessibility
walk: sideways: Settings › Accessibility › Text size, Normal
walk: sideways: Settings › Accessibility › Bold text. Heavier letters everywhere, easier to read.
walk: sideways: Settings › Accessibility › Bold text
walk: sideways: Settings › Accessibility › High contrast
walk: sideways: Settings › Accessibility › Easier reading spacing. More space between letters and lines. Can help with dyslexia.
walk: sideways: Settings › Accessibility › Easier reading spacing
walk: sideways: Settings › Accessibility › Show ticks on switches
walk: sideways: Settings › Accessibility › Bigger buttons. Every button, tab and row at least finger-sized.
walk: sideways: Settings › Accessibility › Bigger buttons
walk: sideways: Settings › Accessibility › No swiping. Nothing happens by swiping; use the buttons instead.
walk: sideways: Settings › Accessibility › No swiping
walk: sideways: Settings › Accessibility › Less motion
walk: sideways: Settings › Accessibility › Messages stay longer. Short messages at the bottom of the screen stay longer.
walk: sideways: Settings › Accessibility › Messages stay longer
walk: sideways: Settings › Accessibility › Phone's accessibility settings
walk: sideways: Settings › Plenty Software
looks at the screen: 1251; shard 4 of 4 walked 6 of the 22 top-level Settings rows it saw
48 screenshots, 0 problems: out/report.md
```
