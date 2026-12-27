# screens-talk-0250-messages-dark: failure

- commit: e16000d816d785760dd28ea17af21f6331975648
- ref: talk-0250
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52103574802
- pictures: in the run's downloads (14 days)
- time: 2026-12-27T13:25:25Z

## Errors
```
PROBLEM: dark: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 065.png)
looks at the screen: 1261; shard 2 of 3 walked 8 of the 20 top-level Settings rows it saw
65 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. dark: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 065.png)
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
walk: dark: Settings › Plenty Connect
walk: dark: Settings › Plenty Connect › Join Plenty Connect
walk: dark: Settings › Other ways to sync
walk: dark: Settings › Other ways to sync › Sync with another device, Off
walk: dark: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: dark: Settings › Other ways to sync › Sync through a folder, Off
walk: dark: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: dark: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: dark: Settings › Recycle bin
walk: dark: Settings › Recycle bin › More options
walk: dark: Settings › Recycle bin › Use the recycle bin
walk: dark: Settings › Tabs
walk: dark: Settings › Tabs › Show the Messages tab
walk: dark: Settings › Tabs › Show the Contacts tab
walk: dark: Settings › Tabs › Open on, The tab used last
walk: dark: Settings › Messages
walk: dark: Settings › Messages › Show character count
walk: dark: Settings › Messages › Use simple characters
walk: dark: Settings › Messages › Enter key sends
walk: dark: Settings › Messages › Delivery reports
walk: dark: Settings › Messages › Send long texts as picture messages
walk: dark: Settings › Messages › Send group texts as picture messages
walk: dark: Settings › Messages › As big as my carrier allows
walk: dark: Settings › Messages › Message preview, First line
walk: dark: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows)
walk: dark: Settings › Messages › Copy button for codes
walk: dark: Settings › Messages › Tidy away codes after a day
walk: dark: Settings › Messages › Offer quick replies
walk: dark: Settings › Messages › Quick replies
walk: dark: Settings › Messages › Quick replies › Add
walk: dark: Settings › Messages › Quick replies › On my way,
walk: dark: Settings › Messages › Quick replies › Running late, be there soon,
walk: dark: Settings › Messages › Quick replies › Move down
walk: dark: Settings › Messages › Quick replies › Move up
walk: dark: Settings › Messages › Quick replies › Sounds good,
walk: dark: Settings › Messages › Quick replies › Thanks!,
walk: dark: Settings › Messages › Archived conversations
walk: dark: Settings › Messages › Keep chats archived
walk: dark: Settings › Messages › Use the recycle bin
walk: dark: Settings › Blocking and scams
walk: dark: Settings › Blocking and scams › Blocked numbers
walk: dark: Settings › Blocking and scams › Import blocked numbers
walk: dark: Settings › Blocking and scams › Blocked words
walk: dark: Settings › Blocking and scams › Blocked words › Block
walk: dark: Settings › Blocking and scams › Block numbers not in contacts
walk: dark: Settings › Blocking and scams › Block hidden numbers
walk: dark: Settings › Blocking and scams › Check calls and texts for scams
walk: dark: Settings › Blocking and scams › Send scam numbers to voicemail
walk: dark: Settings › Notifications
walk: dark: Settings › Notifications › Sounds for people and groups
walk: dark: Settings › Notifications › Muted conversations
walk: dark: Settings › Notifications › Notification settings
walk: dark: Settings › Make it yours
walk: dark: Settings › Make it yours › Theme, True black
walk: dark: Settings › Make it yours › App colour
walk: dark: Settings › Make it yours › Accent
walk: dark: Settings › Make it yours › Same colours in every Plenty app
walk: dark: Settings › Make it yours › Style, Plenty
walk: dark: Settings › Make it yours › Corners, Round
walk: dark: Settings › Make it yours › Spacing, Normal
walk: dark: Settings › Make it yours › Names under the tabs, Always
looks at the screen: 1256; shard 3 of 3 walked 8 of the 20 top-level Settings rows it saw
65 screenshots, 0 problems: out/report.md
```
