# screens-talk-0250-messages-tablet: failure

- commit: e16000d816d785760dd28ea17af21f6331975648
- ref: talk-0250
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52103574802
- pictures: in the run's downloads (14 days)
- time: 2026-12-27T13:25:18Z

## Errors
```
PROBLEM: tablet: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 065.png)
looks at the screen: 1078; shard 2 of 3 walked 8 of the 20 top-level Settings rows it saw
65 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. tablet: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 065.png)
=== shard 3 of 3
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
```
## End of the log
```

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
walk: tablet: Settings › Plenty Connect
walk: tablet: Settings › Plenty Connect › Join Plenty Connect
walk: tablet: Settings › Other ways to sync
walk: tablet: Settings › Other ways to sync › Sync with another device, Off
walk: tablet: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: tablet: Settings › Recycle bin
walk: tablet: Settings › Recycle bin › More options
walk: tablet: Settings › Recycle bin › Use the recycle bin
walk: tablet: Settings › Tabs
walk: tablet: Settings › Tabs › Show the Messages tab
walk: tablet: Settings › Tabs › Show the Contacts tab
walk: tablet: Settings › Tabs › Open on, The tab used last
walk: tablet: Settings › Messages
walk: tablet: Settings › Messages › Show character count
walk: tablet: Settings › Messages › Use simple characters
walk: tablet: Settings › Messages › Enter key sends
walk: tablet: Settings › Messages › Delivery reports
walk: tablet: Settings › Messages › Send long texts as picture messages
walk: tablet: Settings › Messages › Send group texts as picture messages
walk: tablet: Settings › Messages › As big as my carrier allows
walk: tablet: Settings › Messages › Message preview, First line
walk: tablet: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows)
walk: tablet: Settings › Messages › Copy button for codes
walk: tablet: Settings › Messages › Tidy away codes after a day
walk: tablet: Settings › Messages › Offer quick replies
walk: tablet: Settings › Messages › Quick replies
walk: tablet: Settings › Messages › Quick replies › Add
walk: tablet: Settings › Messages › Quick replies › On my way,
walk: tablet: Settings › Messages › Quick replies › Move down
walk: tablet: Settings › Messages › Quick replies › Running late, be there soon,
walk: tablet: Settings › Messages › Quick replies › Move up
walk: tablet: Settings › Messages › Quick replies › Sounds good,
walk: tablet: Settings › Messages › Quick replies › Thanks!,
walk: tablet: Settings › Messages › Archived conversations
walk: tablet: Settings › Messages › Keep chats archived
walk: tablet: Settings › Messages › Use the recycle bin
walk: tablet: Settings › Blocking and scams
walk: tablet: Settings › Blocking and scams › Blocked numbers
walk: tablet: Settings › Blocking and scams › Import blocked numbers
walk: tablet: Settings › Blocking and scams › Blocked words
walk: tablet: Settings › Blocking and scams › Blocked words › Block
walk: tablet: Settings › Blocking and scams › Block numbers not in contacts
walk: tablet: Settings › Blocking and scams › Block hidden numbers
walk: tablet: Settings › Blocking and scams › Check calls and texts for scams
walk: tablet: Settings › Blocking and scams › Send scam numbers to voicemail
walk: tablet: Settings › Notifications
walk: tablet: Settings › Notifications › Sounds for people and groups
walk: tablet: Settings › Notifications › Muted conversations
walk: tablet: Settings › Notifications › Notification settings
walk: tablet: Settings › Make it yours
walk: tablet: Settings › Make it yours › Theme, True black
walk: tablet: Settings › Make it yours › App colour
walk: tablet: Settings › Make it yours › Accent
walk: tablet: Settings › Make it yours › Same colours in every Plenty app
walk: tablet: Settings › Make it yours › Style, Plenty
walk: tablet: Settings › Make it yours › Corners, Round
walk: tablet: Settings › Make it yours › Spacing, Normal
walk: tablet: Settings › Make it yours › Names under the tabs, Always
looks at the screen: 1126; shard 3 of 3 walked 8 of the 20 top-level Settings rows it saw
65 screenshots, 0 problems: out/report.md
```
