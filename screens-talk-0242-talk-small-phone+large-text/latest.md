# screens-talk-0242-talk-small-phone+large-text: failure

- commit: 219d88fccd596b86cb30c9b4533c5a2518652a80
- ref: talk-0242
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51360651833
- pictures: in the run's downloads (14 days)
- time: 2026-12-23T15:38:42Z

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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798037921445.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 2m 13s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: small-phone+large-text: Settings › Your data
walk: small-phone+large-text: Settings › Your data › Choose what to export
walk: small-phone+large-text: Settings › Your data › Choose what to import
walk: small-phone+large-text: Settings › Your data › Transfer between devices
walk: small-phone+large-text: Settings › Your data › Transfer between devices › Save to a folder
walk: small-phone+large-text: Settings › Your data › Transfer between devices › Share
walk: small-phone+large-text: Settings › Your data › Transfer between devices › Send to a device nearby
walk: small-phone+large-text: Settings › Your data › Transfer between devices › From a file
walk: small-phone+large-text: Settings › Your data › What's stored
walk: small-phone+large-text: Settings › Tabs
walk: small-phone+large-text: Settings › Tabs › Show the Calls tab
walk: small-phone+large-text: Settings › Tabs › Show the Messages tab
walk: small-phone+large-text: Settings › Tabs › Show the Contacts tab
walk: small-phone+large-text: Settings › Tabs › Open on, The tab used last
walk: small-phone+large-text: Settings › Messages
walk: small-phone+large-text: Settings › Messages › Show character count
walk: small-phone+large-text: Settings › Messages › Use simple characters
walk: small-phone+large-text: Settings › Messages › Enter key sends
walk: small-phone+large-text: Settings › Messages › Delivery reports
walk: small-phone+large-text: Settings › Messages › Send long texts as picture messages
walk: small-phone+large-text: Settings › Messages › Send group texts as picture messages
walk: small-phone+large-text: Settings › Messages › As big as my carrier allows
walk: small-phone+large-text: Settings › Messages › Message preview, None
walk: small-phone+large-text: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows)
walk: small-phone+large-text: Settings › Messages › Copy button for codes
walk: small-phone+large-text: Settings › Messages › Tidy away codes after a day
walk: small-phone+large-text: Settings › Messages › Offer quick replies
walk: small-phone+large-text: Settings › Messages › Quick replies
walk: small-phone+large-text: Settings › Messages › Quick replies › Add
walk: small-phone+large-text: Settings › Messages › Quick replies › On my way,
walk: small-phone+large-text: Settings › Messages › Quick replies › Move down
walk: small-phone+large-text: Settings › Messages › Quick replies › Running late, be there soon,
walk: small-phone+large-text: Settings › Messages › Quick replies › Move up
walk: small-phone+large-text: Settings › Messages › Quick replies › Sounds good,
walk: small-phone+large-text: Settings › Messages › Quick replies › Thanks!,
walk: small-phone+large-text: Settings › Messages › Archived conversations
walk: small-phone+large-text: Settings › Messages › Keep chats archived
walk: small-phone+large-text: Settings › Messages › Use the recycle bin
walk: small-phone+large-text: Settings › Accounts
walk: small-phone+large-text: Settings › Accounts › This phone, 0 shown
walk: small-phone+large-text: Settings › Accounts › This phone, Hidden
walk: small-phone+large-text: Settings › Accounts › New contacts go to, This phone
walk: small-phone+large-text: Settings › Make it yours
walk: small-phone+large-text: Settings › Make it yours › Theme, True black
walk: small-phone+large-text: Settings › Make it yours › App colour
walk: small-phone+large-text: Settings › Make it yours › Accent
walk: small-phone+large-text: Settings › Make it yours › Same colours in every Plenty app
walk: small-phone+large-text: Settings › Make it yours › Style, Plenty
walk: small-phone+large-text: Settings › Make it yours › Corners, Round
walk: small-phone+large-text: Settings › Make it yours › Spacing, Normal
walk: small-phone+large-text: Settings › Make it yours › Names under the tabs, Always
walk: small-phone+large-text: Settings › Format
walk: small-phone+large-text: Settings › Format › Date format, Region default: 23/12/2026
walk: small-phone+large-text: Settings › Format › Time format, Region default: 12-hour
```
