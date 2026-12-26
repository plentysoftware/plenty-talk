# screens-talk-0249-release-2-messages-small-phone+large-text: success

- commit: 7cd0fa82f32f746c6ddb82718f4a4d217527b5c9
- ref: talk-0249-release-2
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51886737743
- pictures: in the run's downloads (14 days)
- time: 2026-12-26T05:53:30Z

## Errors
```
```
## End of the log
```
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createPhoneDebugApkListingFileRedirect
> Task :app:assemblePhoneDebug
> Task :app:preTalkDebugBuild UP-TO-DATE
> Task :app:mergeTalkDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateTalkDebugResValues
> Task :app:generateTalkDebugResources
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798254151767.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 1m 15s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: small-phone+large-text: Settings › Backups
walk: small-phone+large-text: Settings › Backups › Backup folder, Not chosen
walk: small-phone+large-text: Settings › Backups › How often, Off
walk: small-phone+large-text: Settings › Backups › Keep, The newest 7
walk: small-phone+large-text: Settings › Backups › Password for backups
walk: small-phone+large-text: Settings › Backups › Back up now, Never
walk: small-phone+large-text: Settings › Recycle bin
walk: small-phone+large-text: Settings › Recycle bin › Use the recycle bin
walk: small-phone+large-text: Settings › Blocking and scams
walk: small-phone+large-text: Settings › Blocking and scams › Blocked numbers
walk: small-phone+large-text: Settings › Blocking and scams › Import blocked numbers
walk: small-phone+large-text: Settings › Blocking and scams › Blocked words
walk: small-phone+large-text: Settings › Blocking and scams › Blocked words › Block
walk: small-phone+large-text: Settings › Blocking and scams › Block numbers not in contacts
walk: small-phone+large-text: Settings › Blocking and scams › Block hidden numbers
walk: small-phone+large-text: Settings › Blocking and scams › Check calls and texts for scams
walk: small-phone+large-text: Settings › Blocking and scams › Send scam numbers to voicemail
walk: small-phone+large-text: Settings › Notifications
walk: small-phone+large-text: Settings › Notifications › Sounds for people and groups
walk: small-phone+large-text: Settings › Notifications › Muted conversations
walk: small-phone+large-text: Settings › Notifications › Notification settings
walk: small-phone+large-text: Settings › Format
walk: small-phone+large-text: Settings › Format › Date format, Region default: 26/12/2026
walk: small-phone+large-text: Settings › Format › Time format, Region default: 12-hour
walk: small-phone+large-text: Settings › Plenty Software
looks at the screen: 818; shard 3 of 3 walked 6 of the 20 top-level Settings rows it saw
27 screenshots, 0 problems: out/report.md
```
