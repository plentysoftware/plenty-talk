# screens-talk-0242-talk-sideways: failure

- commit: 219d88fccd596b86cb30c9b4533c5a2518652a80
- ref: talk-0242
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51371109995
- pictures: in the run's downloads (14 days)
- time: 2026-12-23T16:41:36Z

## Errors
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798041546654.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 47s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: sideways: Settings › Other ways to sync
walk: sideways: Settings › Other ways to sync › Sync with another device, Off
walk: sideways: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: sideways: Settings › Other ways to sync › Sync through a folder, Off
walk: sideways: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: sideways: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: sideways: Settings › Backups
walk: sideways: Settings › Backups › Backup folder, Not chosen
walk: sideways: Settings › Backups › How often, Off
walk: sideways: Settings › Backups › Keep, The newest 7
walk: sideways: Settings › Backups › Password for backups
walk: sideways: Settings › Backups › OK
walk: sideways: Settings › Backups › Back up now, Never
(rows of Backups not walked: its last look kept as shots/018-end-Backups.xml)
walk: sideways: Settings › Tabs
walk: sideways: Settings › Tabs › Show the Calls tab
walk: sideways: Settings › Tabs › Show the Messages tab
walk: sideways: Settings › Tabs › Show the Contacts tab
walk: sideways: Settings › Tabs › Open on, The tab used last
walk: sideways: Settings › Voicemail
walk: sideways: Settings › Voicemail › Voicemail messages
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
walk: sideways: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: sideways: Settings › Contacts › Birthdays in Plenty Calendar
walk: sideways: Settings › Contacts › Find duplicates
walk: sideways: Settings › Accounts
walk: sideways: Settings › Accounts › This phone, 0 shown
walk: sideways: Settings › Accounts › This phone, Hidden
walk: sideways: Settings › Accounts › New contacts go to, This phone
walk: sideways: Settings › Permissions
walk: sideways: Settings › Permissions › Contacts, Not allowed
walk: sideways: Settings › Permissions › Phone, Not allowed
walk: sideways: Settings › Permissions › Texts, Not allowed
walk: sideways: Settings › Permissions › Notifications, Allowed
walk: sideways: Settings › Permissions › Nearby devices, Not allowed
walk: sideways: Settings › Permissions › App permissions
```
