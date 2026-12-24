# screens-talk-0246-phone-small-phone+large-text: failure

- commit: 4a1662c0f5c35a2ecd4bed68453e37a3504ffce9
- ref: talk-0246
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51654796709
- pictures: in the run's downloads (14 days)
- time: 2026-12-24T20:21:18Z

## Errors
```
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798141492903.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 37s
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
walk: small-phone+large-text: Settings › Tabs › Show the Contacts tab
walk: small-phone+large-text: Settings › Tabs › Open on, The tab used last
walk: small-phone+large-text: Settings › Contacts
walk: small-phone+large-text: Settings › Contacts › Tapping a contact, Opens their page
walk: small-phone+large-text: Settings › Contacts › Use nickname first
walk: small-phone+large-text: Settings › Contacts › Name to show, First name
walk: small-phone+large-text: Settings › Contacts › Import contacts from a file
walk: small-phone+large-text: Settings › Contacts › Merge duplicate contacts
walk: small-phone+large-text: Settings › Contacts › Show private contacts
walk: small-phone+large-text: Settings › Contacts › Start names with surname
walk: small-phone+large-text: Settings › Contacts › Format phone numbers
walk: small-phone+large-text: Settings › Contacts › Only contacts with numbers
walk: small-phone+large-text: Settings › Contacts › Show contact photos
walk: small-phone+large-text: Settings › Contacts › Show numbers in the list
walk: small-phone+large-text: Settings › Contacts › Emergency contacts
walk: small-phone+large-text: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: small-phone+large-text: Settings › Contacts › Birthdays in Plenty Calendar
walk: small-phone+large-text: Settings › Contacts › Find duplicates
walk: small-phone+large-text: Settings › Notifications
walk: small-phone+large-text: Settings › Notifications › Notification settings
walk: small-phone+large-text: Settings › Accessibility
walk: small-phone+large-text: Settings › Accessibility › Text size, Normal
walk: small-phone+large-text: Settings › Accessibility › Bold text. Heavier letters everywhere, easier to read.
walk: small-phone+large-text: Settings › Accessibility › Bold text
walk: small-phone+large-text: Settings › Accessibility › High contrast
```
