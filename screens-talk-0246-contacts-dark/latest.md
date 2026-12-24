# screens-talk-0246-contacts-dark: failure

- commit: 2156bb7637fa33e4e11febb5add6c2b8bdb895c6
- ref: talk-0246
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51598442632
- pictures: in the run's downloads (14 days)
- time: 2026-12-24T14:39:10Z

## Errors
```
PROBLEM: dark: Settings › Your data › Select all: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 015.png)
walk: dark: Settings › Your data › Select none
walk: dark: Settings › Your data › Choose what to import
walk: dark: Settings › Your data › Choose what to import
PROBLEM: dark: Settings › Your data › Choose what to import: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 017.png)
walk: dark: Settings › Your data › Transfer between devices
walk: dark: Settings › Your data › Transfer between devices
PROBLEM: dark: Settings › Your data › Transfer between devices: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 018.png)
walk: dark: Settings › Your data › What's stored
walk: dark: Settings › Your data › What's stored
PROBLEM: dark: Settings › Your data › What's stored: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 019.png)
(rows of Your data not walked: its last look kept as shots/019-end-Your-data.xml)
walk: dark: Settings › Recycle bin
walk: dark: Settings › Recycle bin › Use the recycle bin
walk: dark: Settings › Blocking and scams
```
## End of the log
```
> Task :app:packageTalkDebugResources
> Task :app:processTalkDebugNavigationResources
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798120781558.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 38s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: dark: Settings › Other ways to sync
walk: dark: Settings › Other ways to sync › Sync with another device, Off
walk: dark: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: dark: Settings › Other ways to sync › Sync through a folder, Off
walk: dark: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: dark: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: dark: Settings › Backups
walk: dark: Settings › Backups › Backup folder, Not chosen
walk: dark: Settings › Backups › How often, Off
walk: dark: Settings › Backups › Keep, The newest 7
walk: dark: Settings › Backups › Password for backups
walk: dark: Settings › Backups › Back up now, Never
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
walk: dark: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: dark: Settings › Contacts › Birthdays in Plenty Calendar
walk: dark: Settings › Contacts › Find duplicates
walk: dark: Settings › Accounts
walk: dark: Settings › Accounts › This phone, 0 shown
walk: dark: Settings › Accounts › This phone, Hidden
walk: dark: Settings › Accounts › New contacts go to, This phone
walk: dark: Settings › Permissions
walk: dark: Settings › Permissions › Contacts, Not allowed
walk: dark: Settings › Permissions › Notifications, Allowed
```
