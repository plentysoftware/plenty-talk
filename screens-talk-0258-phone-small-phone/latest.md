# screens-talk-0258-phone-small-phone: success

- commit: 98a8ba94abb3dac940982d26ddc91e4616c229d1
- ref: talk-0258
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/53241815944
- pictures: in the run's downloads (14 days)
- time: 2027-01-02T06:41:58Z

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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798860900517.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 55s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: small-phone: Settings › Other ways to sync
walk: small-phone: Settings › Other ways to sync › Sync with another device, Off
walk: small-phone: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: small-phone: Settings › Contact list
walk: small-phone: Settings › Contact list › Tapping a contact, Opens their page
walk: small-phone: Settings › Contact list › Use nickname first
walk: small-phone: Settings › Contact list › Name to show, First name
walk: small-phone: Settings › Contact list › Also keep them in your phone's contacts list. Lets car kits, watches and other apps see your Plenty Connect contacts
walk: small-phone: Settings › Contact list › Also keep them in your phone's contacts list
walk: small-phone: Settings › Contact list › Import contacts from a file
walk: small-phone: Settings › Contact list › Scan a business card or sign
walk: small-phone: Settings › Contact list › Download what scanning needs on Wi-Fi only
walk: small-phone: Settings › Contact list › Merge duplicate contacts
walk: small-phone: Settings › Contact list › My card
walk: small-phone: Settings › Contact list › Start names with surname
walk: small-phone: Settings › Contact list › Format phone numbers
walk: small-phone: Settings › Contact list › Only contacts with numbers
walk: small-phone: Settings › Contact list › Show contact photos
walk: small-phone: Settings › Contact list › Show numbers in the list
walk: small-phone: Settings › Contact list › Remind me about important dates
walk: small-phone: Settings › Contact list › Gift ideas
walk: small-phone: Settings › Contact list › A week before
walk: small-phone: Settings › Contact list › On the day
walk: small-phone: Settings › Contact list › At, 9:00 am
walk: small-phone: Settings › Contact list › Remind me for, Favourites and family
walk: small-phone: Settings › Contact list › Emergency contacts
walk: small-phone: Settings › Contact list › Emergency contacts › Emergency information on your phone
walk: small-phone: Settings › Contact list › People to check in on
walk: small-phone: Settings › Contact list › Birthdays in Plenty Calendar
walk: small-phone: Settings › Contact list › Find duplicates
walk: small-phone: Settings › Contact list › Tidy up
walk: small-phone: Settings › Contact list › Tidy up › More options
walk: small-phone: Settings › Contact list › Suggest at the top of Contacts
walk: small-phone: Settings › Use settings from a file
walk: small-phone: Settings › Notifications
walk: small-phone: Settings › Notifications › Notification settings
walk: small-phone: Settings › Language and region
walk: small-phone: Settings › Language and region › Language, English
walk: small-phone: Settings › Language and region › Region, As the phone: Australia
looks at the screen: 1078; shard 4 of 4 walked 5 of the 23 top-level Settings rows it saw
45 screenshots, 0 problems: out/report.md
```
