# screens-talk-0255-messages: failure

- commit: 8744f9254399a274b62508c9b2719491a442e8b9
- ref: talk-0255
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52813035107
- pictures: in the run's downloads (14 days)
- time: 2026-12-30T19:14:08Z

## Errors
```
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798655712517.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 44s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: normal: Settings › Contact list
walk: normal: Settings › Contact list › Tapping a contact, Opens their page
walk: normal: Settings › Contact list › Use nickname first
walk: normal: Settings › Contact list › Name to show, First name
walk: normal: Settings › Contact list › Import contacts from a file
walk: normal: Settings › Contact list › Merge duplicate contacts
walk: normal: Settings › Contact list › Show private contacts
walk: normal: Settings › Contact list › Start names with surname
walk: normal: Settings › Contact list › Format phone numbers
walk: normal: Settings › Contact list › Only contacts with numbers
walk: normal: Settings › Contact list › Show contact photos
walk: normal: Settings › Contact list › Show numbers in the list
walk: normal: Settings › Contact list › Emergency contacts
walk: normal: Settings › Contact list › Emergency contacts › Emergency information on your phone
walk: normal: Settings › Contact list › People to check in on
walk: normal: Settings › Contact list › Birthdays in Plenty Calendar
walk: normal: Settings › Contact list › Find duplicates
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
walk: normal: Settings › Make it yours › Corners, Round
walk: normal: Settings › Make it yours › Spacing, Normal
walk: normal: Settings › Make it yours › Names under the tabs, Always
walk: normal: Settings › Format
walk: normal: Settings › Format › Date format, Use device default (30/12/2026)
walk: normal: Settings › Format › Time format, Use device default (12-hour)
walk: normal: Settings › Help
walk: normal: Settings › Help › How do I make Talk my phone and texting app?
walk: normal: Settings › Help › Where are my calls, texts and contacts?
walk: normal: Settings › Help › How does the scam check work?
walk: normal: Settings › Help › Is it really free? What's the catch?
walk: normal: Settings › Help › Do I need a server or an account?
walk: normal: Settings › Help › How do I keep my things safe?
walk: normal: Settings › Help › How do I get updates?
walk: normal: Settings › Help › More help on the web
walk: normal: Settings › Plenty Software
```
