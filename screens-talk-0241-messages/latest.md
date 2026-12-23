# screens-talk-0241-messages: failure

- commit: de8127cca9e16cb94a7c384471bbacbff7871bc7
- ref: talk-0241
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51281235529
- time: 2026-12-23T09:56:54Z

## Errors
```
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798014358140.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 46s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Other ways to sync
walk: normal: Settings › Other ways to sync › Sync with another device, Off
walk: normal: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: normal: Settings › Other ways to sync › Sync through a folder, Off
walk: normal: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: normal: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: normal: Settings › Backups
walk: normal: Settings › Backups › Backup folder, Not chosen
walk: normal: Settings › Backups › How often, Off
walk: normal: Settings › Backups › Keep, The newest 7
walk: normal: Settings › Backups › Password for backups
walk: normal: Settings › Backups › Back up now, Never
walk: normal: Settings › Tabs
walk: normal: Settings › Tabs › Show the Messages tab
walk: normal: Settings › Tabs › Show the Contacts tab
walk: normal: Settings › Tabs › Open on, The tab used last
walk: normal: Settings › Contacts
walk: normal: Settings › Contacts › Tapping a contact, Opens their page
walk: normal: Settings › Contacts › Use nickname first
walk: normal: Settings › Contacts › Name to show, First name
walk: normal: Settings › Contacts › Import contacts from a file
walk: normal: Settings › Contacts › Merge duplicate contacts
walk: normal: Settings › Contacts › Show private contacts
walk: normal: Settings › Contacts › Start names with surname
walk: normal: Settings › Contacts › Format phone numbers
walk: normal: Settings › Contacts › Only contacts with numbers
walk: normal: Settings › Contacts › Show contact photos
walk: normal: Settings › Contacts › Show numbers in the list
walk: normal: Settings › Contacts › Emergency contacts
walk: normal: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: normal: Settings › Contacts › Birthdays in Plenty Calendar
walk: normal: Settings › Contacts › Find duplicates
walk: normal: Settings › Accounts
walk: normal: Settings › Accounts › This phone, 0 shown
walk: normal: Settings › Accounts › This phone, Hidden
walk: normal: Settings › Accounts › New contacts go to, This phone
walk: normal: Settings › Permissions
walk: normal: Settings › Permissions › Contacts, Not allowed
walk: normal: Settings › Permissions › Texts, Not allowed
walk: normal: Settings › Permissions › Notifications, Allowed
walk: normal: Settings › Permissions › App permissions
walk: normal: Settings › Accessibility
walk: normal: Settings › Accessibility › Text size, Normal
walk: normal: Settings › Accessibility › Bold text. Heavier letters everywhere, easier to read.
walk: normal: Settings › Accessibility › Bold text
walk: normal: Settings › Accessibility › High contrast
walk: normal: Settings › Accessibility › Easier reading spacing. More space between letters and lines. Can help with dyslexia.
walk: normal: Settings › Accessibility › Easier reading spacing
walk: normal: Settings › Accessibility › Show ticks on switches
walk: normal: Settings › Accessibility › Bigger buttons. Every button, tab and row at least finger-sized.
walk: normal: Settings › Accessibility › Bigger buttons
walk: normal: Settings › Accessibility › No swiping. Nothing happens by swiping; use the buttons instead.
walk: normal: Settings › Accessibility › No swiping
walk: normal: Settings › Accessibility › Less motion
walk: normal: Settings › Accessibility › Messages stay longer. Short messages at the bottom of the screen stay longer.
walk: normal: Settings › Accessibility › Messages stay longer
walk: normal: Settings › Accessibility › Phone's accessibility settings
```
