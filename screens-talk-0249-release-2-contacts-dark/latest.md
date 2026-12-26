# screens-talk-0249-release-2-contacts-dark: success

- commit: 7cd0fa82f32f746c6ddb82718f4a4d217527b5c9
- ref: talk-0249-release-2
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51886737743
- pictures: in the run's downloads (14 days)
- time: 2026-12-26T05:54:43Z

## Errors
```
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798254151767.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 1m 15s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: dark: Settings › Other ways to sync
walk: dark: Settings › Other ways to sync › Sync with another device, Off
walk: dark: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: dark: Settings › Other ways to sync › Sync through a folder, Off
walk: dark: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: dark: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: dark: Settings › Contacts
walk: dark: Settings › Contacts › Tapping a contact, Opens their page
walk: dark: Settings › Contacts › Use nickname first
walk: dark: Settings › Contacts › Name to show, First name
walk: dark: Settings › Contacts › Import contacts from a file
walk: dark: Settings › Contacts › Merge duplicate contacts
walk: dark: Settings › Contacts › Show private contacts
walk: dark: Settings › Contacts › Start names with surname
walk: dark: Settings › Contacts › Format phone numbers
walk: dark: Settings › Contacts › Only contacts with numbers
walk: dark: Settings › Contacts › Show contact photos
walk: dark: Settings › Contacts › Show numbers in the list
walk: dark: Settings › Contacts › Emergency contacts
walk: dark: Settings › Contacts › Emergency contacts › Emergency information on your phone
walk: dark: Settings › Contacts › People to check in on
walk: dark: Settings › Contacts › Birthdays in Plenty Calendar
walk: dark: Settings › Contacts › Find duplicates
walk: dark: Settings › Blocking and scams
walk: dark: Settings › Blocking and scams › Blocked numbers
walk: dark: Settings › Blocking and scams › Import blocked numbers
walk: dark: Settings › Blocking and scams › Block numbers not in contacts
walk: dark: Settings › Blocking and scams › Block hidden numbers
walk: dark: Settings › Notifications
walk: dark: Settings › Notifications › Notification settings
walk: dark: Settings › Permissions
walk: dark: Settings › Permissions › Contacts, Not allowed
walk: dark: Settings › Permissions › Notifications, Allowed
walk: dark: Settings › Permissions › App permissions
walk: dark: Settings › Make it yours
walk: dark: Settings › Make it yours › Theme, True black
walk: dark: Settings › Make it yours › App colour
walk: dark: Settings › Make it yours › Accent
walk: dark: Settings › Make it yours › Same colours in every Plenty app
walk: dark: Settings › Make it yours › Style, Plenty
walk: dark: Settings › Make it yours › Corners, Round
walk: dark: Settings › Make it yours › Spacing, Normal
walk: dark: Settings › Language and region
walk: dark: Settings › Language and region › Language, English
walk: dark: Settings › Language and region › Region, As the phone: Australia
walk: dark: Settings › About
walk: dark: Settings › About › App version, 0.24.9
walk: dark: Settings › About › Core version, 0.34.8
walk: dark: Settings › About › Made by, Plenty Software
walk: dark: Settings › About › What's new
walk: dark: Settings › About › Privacy
walk: dark: Settings › Plenty Software
looks at the screen: 1193; shard 2 of 2 walked 9 of the 18 top-level Settings rows it saw
47 screenshots, 0 problems: out/report.md
```
