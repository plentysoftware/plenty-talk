# screens-talk-0254-messages-small-phone: success

- commit: 8254d0de5ac88a94330e725e7b706c91ebcc6ebd
- ref: talk-0254
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52761708961
- pictures: in the run's downloads (14 days)
- time: 2026-12-30T17:42:49Z

## Errors
```
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798638505367.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 33s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: small-phone: Settings › Other ways to sync
walk: small-phone: Settings › Other ways to sync › Sync with another device, Off
walk: small-phone: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: small-phone: Settings › Texts
walk: small-phone: Settings › Texts › Show character count
walk: small-phone: Settings › Texts › Use simple characters
walk: small-phone: Settings › Texts › Enter key sends
walk: small-phone: Settings › Texts › Delivery reports
walk: small-phone: Settings › Texts › Send long texts as picture messages
walk: small-phone: Settings › Texts › Send group texts as picture messages
walk: small-phone: Settings › Texts › As big as my carrier allows
walk: small-phone: Settings › Texts › Message preview, First line
walk: small-phone: Settings › Texts › Order of conversations, Unread first
walk: small-phone: Settings › Texts › On the lock screen, Everything (as the phone's own setting allows)
walk: small-phone: Settings › Texts › Copy button for codes
walk: small-phone: Settings › Texts › Tidy away codes after a day
walk: small-phone: Settings › Texts › Offer quick replies
walk: small-phone: Settings › Texts › Quick replies
walk: small-phone: Settings › Texts › Quick replies › Add
walk: small-phone: Settings › Texts › Quick replies › On my way,
walk: small-phone: Settings › Texts › Quick replies › Running late, be there soon,
walk: small-phone: Settings › Texts › Quick replies › Move down
walk: small-phone: Settings › Texts › Quick replies › Move up
walk: small-phone: Settings › Texts › Quick replies › Sounds good,
walk: small-phone: Settings › Texts › Quick replies › Thanks!,
walk: small-phone: Settings › Texts › Archived conversations
walk: small-phone: Settings › Texts › Scheduled texts
walk: small-phone: Settings › Texts › Group names
walk: small-phone: Settings › Texts › Keep chats archived
walk: small-phone: Settings › Texts › Use the recycle bin
walk: small-phone: Settings › Accounts
walk: small-phone: Settings › Accounts › This phone, 0 shown
walk: small-phone: Settings › Accounts › This phone, Hidden
walk: small-phone: Settings › Accounts › New contacts go to, This phone
walk: small-phone: Settings › Privacy and security
walk: small-phone: Settings › Privacy and security › App lock, Off
walk: small-phone: Settings › Privacy and security › Hide from screenshots
walk: small-phone: Settings › Privacy and security › Lock the data on this phone. Off: this phone isn't joined
walk: small-phone: Settings › Privacy and security › Lock the data on this phone. On
walk: small-phone: Settings › Privacy and security › Lock the data on this phone
walk: small-phone: Settings › About
walk: small-phone: Settings › About › App version, 0.25.4
walk: small-phone: Settings › About › Core version, 0.35.0
walk: small-phone: Settings › About › Made by, Plenty Software
walk: small-phone: Settings › About › What's new
looks at the screen: 1122; shard 4 of 4 walked 5 of the 20 top-level Settings rows it saw
54 screenshots, 0 problems: out/report.md
```
