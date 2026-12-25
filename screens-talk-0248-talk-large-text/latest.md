# screens-talk-0248-talk-large-text: failure

- commit: a17cd4fdb4d28787e4d0aff76064fea0e6ebe91e
- ref: talk-0248
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51777782974
- pictures: in the run's downloads (14 days)
- time: 2026-12-25T13:23:40Z

## Errors
```
PROBLEM: large-text: Settings › Messages › Quick replies › Move down: seen, never walked (in sight at the page's end, held back: under On my way, (android.widget.Button, [16,342][320,418])) (picture 063.png)
looks at the screen: 1332; shard 3 of 3 walked 7 of the 22 top-level Settings rows it saw
63 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. large-text: Settings › Messages › Quick replies › Move down: seen, never walked (in sight at the page's end, held back: under On my way, (android.widget.Button, [16,342][320,418])) (picture 063.png)
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798198669087.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 45s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: large-text: Settings › Your data
walk: large-text: Settings › Your data › Choose what to export
walk: large-text: Settings › Your data › Choose what to import
walk: large-text: Settings › Your data › Transfer between devices
walk: large-text: Settings › Your data › Transfer between devices › Save to a folder
walk: large-text: Settings › Your data › Transfer between devices › Share
walk: large-text: Settings › Your data › Transfer between devices › Send to a device nearby
walk: large-text: Settings › Your data › Transfer between devices › From a file
walk: large-text: Settings › Your data › What's stored
walk: large-text: Settings › Tabs
walk: large-text: Settings › Tabs › Show the Calls tab
walk: large-text: Settings › Tabs › Show the Messages tab
walk: large-text: Settings › Tabs › Show the Contacts tab
walk: large-text: Settings › Tabs › Open on, The tab used last
walk: large-text: Settings › Messages
walk: large-text: Settings › Messages › Show character count
walk: large-text: Settings › Messages › Use simple characters
walk: large-text: Settings › Messages › Enter key sends
walk: large-text: Settings › Messages › Delivery reports
walk: large-text: Settings › Messages › Send long texts as picture messages
walk: large-text: Settings › Messages › Send group texts as picture messages
walk: large-text: Settings › Messages › As big as my carrier allows
walk: large-text: Settings › Messages › Message preview, First line
walk: large-text: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows)
walk: large-text: Settings › Messages › Copy button for codes
walk: large-text: Settings › Messages › Tidy away codes after a day
walk: large-text: Settings › Messages › Offer quick replies
walk: large-text: Settings › Messages › Quick replies
walk: large-text: Settings › Messages › Quick replies › Add
walk: large-text: Settings › Messages › Quick replies › On my way,
walk: large-text: Settings › Messages › Quick replies › Running late, be there soon,
walk: large-text: Settings › Messages › Quick replies › Move up
walk: large-text: Settings › Messages › Quick replies › Sounds good,
walk: large-text: Settings › Messages › Quick replies › Thanks!,
held back: large-text: Settings › Messages › Quick replies › Move down: under On my way, (android.widget.Button, [16,342][320,418])
(rows of Quick replies not walked: its last look kept as shots/040-end-Quick-replies.xml)
walk: large-text: Settings › Messages › Archived conversations
walk: large-text: Settings › Messages › Keep chats archived
walk: large-text: Settings › Messages › Use the recycle bin
walk: large-text: Settings › Accounts
walk: large-text: Settings › Accounts › This phone, 0 shown
walk: large-text: Settings › Accounts › This phone, Hidden
walk: large-text: Settings › Accounts › New contacts go to, This phone
walk: large-text: Settings › Make it yours
walk: large-text: Settings › Make it yours › Theme, True black
walk: large-text: Settings › Make it yours › App colour
walk: large-text: Settings › Make it yours › Accent
walk: large-text: Settings › Make it yours › Same colours in every Plenty app
walk: large-text: Settings › Make it yours › Style, Plenty
walk: large-text: Settings › Make it yours › Corners, Round
walk: large-text: Settings › Make it yours › Spacing, Normal
walk: large-text: Settings › Make it yours › Names under the tabs, Always
walk: large-text: Settings › Format
walk: large-text: Settings › Format › Date format, Region default: 25/12/2026
walk: large-text: Settings › Format › Time format, Region default: 12-hour
walk: large-text: Settings › About
walk: large-text: Settings › About › App version, 0.24.8
walk: large-text: Settings › About › Core version, 0.34.6
walk: large-text: Settings › About › Made by, Plenty Software
walk: large-text: Settings › About › What's new
walk: large-text: Settings › About › Privacy
walk: large-text: Settings › About › Privacy
PROBLEM: large-text: Settings › Messages › Quick replies › Move down: seen, never walked (in sight at the page's end, held back: under On my way, (android.widget.Button, [16,342][320,418])) (picture 063.png)
looks at the screen: 1332; shard 3 of 3 walked 7 of the 22 top-level Settings rows it saw
63 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. large-text: Settings › Messages › Quick replies › Move down: seen, never walked (in sight at the page's end, held back: under On my way, (android.widget.Button, [16,342][320,418])) (picture 063.png)
```
