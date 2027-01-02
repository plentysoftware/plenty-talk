# screens-talk-0258-phone-tablet: success

- commit: 1f3a45c1d2dbfc47f8e24930870ba924da427a17
- ref: talk-0258
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/53266628836
- pictures: in the run's downloads (14 days)
- time: 2027-01-02T10:32:39Z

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
Unable to strip the following libraries, packaging them as they are: libc++_shared.so, libocrs.so, libplenty_talk.so, librten.so. Run with --info option to learn more.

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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798875495054.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 38s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: tablet: Settings › Other ways to sync
walk: tablet: Settings › Other ways to sync › Sync with another device, Off
walk: tablet: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: tablet: Settings › Contact list
walk: tablet: Settings › Contact list › Tapping a contact, Opens their page
walk: tablet: Settings › Contact list › Use nickname first
walk: tablet: Settings › Contact list › Name to show, First name
walk: tablet: Settings › Contact list › Also keep them in your phone's contacts list. Lets car kits, watches and other apps see your Plenty Connect contacts
walk: tablet: Settings › Contact list › Also keep them in your phone's contacts list
walk: tablet: Settings › Contact list › Import contacts from a file
walk: tablet: Settings › Contact list › Scan a business card or sign
walk: tablet: Settings › Contact list › Download what scanning needs on Wi-Fi only
walk: tablet: Settings › Contact list › Merge duplicate contacts
walk: tablet: Settings › Contact list › My card
walk: tablet: Settings › Contact list › Start names with surname
walk: tablet: Settings › Contact list › Format phone numbers
walk: tablet: Settings › Contact list › Only contacts with numbers
walk: tablet: Settings › Contact list › Show contact photos
walk: tablet: Settings › Contact list › Show numbers in the list
walk: tablet: Settings › Contact list › Remind me about important dates
walk: tablet: Settings › Contact list › A week before
walk: tablet: Settings › Contact list › On the day
walk: tablet: Settings › Contact list › At, 9:00 am
walk: tablet: Settings › Contact list › Remind me for, Favourites and family
walk: tablet: Settings › Contact list › Gift ideas
walk: tablet: Settings › Contact list › Emergency contacts
walk: tablet: Settings › Contact list › Emergency contacts › Emergency information on your phone
walk: tablet: Settings › Contact list › People to check in on
walk: tablet: Settings › Contact list › Birthdays in Plenty Calendar
walk: tablet: Settings › Contact list › Find duplicates
walk: tablet: Settings › Contact list › Tidy up
walk: tablet: Settings › Contact list › Tidy up › More options
walk: tablet: Settings › Contact list › Suggest at the top of Contacts
walk: tablet: Settings › Use settings from a file
walk: tablet: Settings › Notifications
walk: tablet: Settings › Notifications › Notification settings
walk: tablet: Settings › Language and region
walk: tablet: Settings › Language and region › Language, English
walk: tablet: Settings › Language and region › Region, As the phone: Australia
looks at the screen: 934; shard 4 of 4 walked 5 of the 23 top-level Settings rows it saw
45 screenshots, 0 problems: out/report.md
```
