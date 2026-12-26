# screens-talk-0249-messages: failure

- commit: 7d44ee88605f99aeb8ea3d40c9e81e30c97153e7
- ref: talk-0249
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51856348569
- pictures: in the run's downloads (14 days)
- time: 2026-12-26T00:00:38Z

## Errors
```
PROBLEM: normal: normal: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 033.png)
walk: normal: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: normal: Settings › Contacts › People to check in on
walk: normal: Settings › Contacts › Birthdays in Plenty Calendar
walk: normal: Settings › Contacts › Find duplicates
--
Every problem found (1, each printed as PROBLEM when found):
  1. normal: normal: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 033.png)
=== shard 2 of 2
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
```
## End of the log
```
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
walk: normal: Settings › Other ways to sync
walk: normal: Settings › Other ways to sync › Sync with another device, Off
walk: normal: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: normal: Settings › Other ways to sync › Sync through a folder, Off
walk: normal: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: normal: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: normal: Settings › Tabs
walk: normal: Settings › Tabs › Show the Messages tab
walk: normal: Settings › Tabs › Show the Contacts tab
walk: normal: Settings › Tabs › Open on, The tab used last
walk: normal: Settings › Messages
walk: normal: Settings › Messages › Show character count
walk: normal: Settings › Messages › Use simple characters
walk: normal: Settings › Messages › Enter key sends
walk: normal: Settings › Messages › Delivery reports
walk: normal: Settings › Messages › Send long texts as picture messages
walk: normal: Settings › Messages › Send group texts as picture messages
walk: normal: Settings › Messages › As big as my carrier allows
walk: normal: Settings › Messages › Message preview, First line
walk: normal: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows)
walk: normal: Settings › Messages › Copy button for codes
walk: normal: Settings › Messages › Tidy away codes after a day
walk: normal: Settings › Messages › Offer quick replies
walk: normal: Settings › Messages › Quick replies
walk: normal: Settings › Messages › Quick replies › Add
walk: normal: Settings › Messages › Quick replies › On my way,
walk: normal: Settings › Messages › Quick replies › Running late, be there soon,
walk: normal: Settings › Messages › Quick replies › Move down
walk: normal: Settings › Messages › Quick replies › Move up
walk: normal: Settings › Messages › Quick replies › Sounds good,
walk: normal: Settings › Messages › Quick replies › Thanks!,
walk: normal: Settings › Messages › Archived conversations
walk: normal: Settings › Messages › Keep chats archived
walk: normal: Settings › Messages › Use the recycle bin
walk: normal: Settings › Blocking and scams
walk: normal: Settings › Blocking and scams › Blocked numbers
walk: normal: Settings › Blocking and scams › Import blocked numbers
walk: normal: Settings › Blocking and scams › Blocked words
walk: normal: Settings › Blocking and scams › Blocked words › Block
walk: normal: Settings › Blocking and scams › Block numbers not in contacts
walk: normal: Settings › Blocking and scams › Block hidden numbers
walk: normal: Settings › Blocking and scams › Check calls and texts for scams
walk: normal: Settings › Blocking and scams › Send scam numbers to voicemail
walk: normal: Settings › Notifications
walk: normal: Settings › Notifications › Sounds for people and groups
walk: normal: Settings › Notifications › Muted conversations
walk: normal: Settings › Notifications › Notification settings
walk: normal: Settings › Permissions
walk: normal: Settings › Permissions › Contacts, Not allowed
walk: normal: Settings › Permissions › Texts, Not allowed
walk: normal: Settings › Permissions › Notifications, Allowed
walk: normal: Settings › Permissions › App permissions
walk: normal: Settings › Make it yours
walk: normal: Settings › Make it yours › Theme, True black
walk: normal: Settings › Make it yours › App colour
walk: normal: Settings › Make it yours › Accent
walk: normal: Settings › Make it yours › Same colours in every Plenty app
walk: normal: Settings › Make it yours › Style, Plenty
```
