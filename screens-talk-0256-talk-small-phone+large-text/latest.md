# screens-talk-0256-talk-small-phone+large-text: success

- commit: 0faf35a46960f37f419b3c44d72d809cad7830ca
- ref: talk-0256
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52945905942
- pictures: in the run's downloads (14 days)
- time: 2026-12-31T13:31:58Z

## Errors
```
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798712317050.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 35s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: small-phone+large-text: Settings › Tabs
walk: small-phone+large-text: Settings › Tabs › Show the Calls tab
walk: small-phone+large-text: Settings › Tabs › Show the Messages tab
walk: small-phone+large-text: Settings › Tabs › Show the Contacts tab
walk: small-phone+large-text: Settings › Tabs › Open on, The tab used last
walk: small-phone+large-text: Settings › Contact list
walk: small-phone+large-text: Settings › Contact list › Tapping a contact, Opens their page
walk: small-phone+large-text: Settings › Contact list › Use nickname first
walk: small-phone+large-text: Settings › Contact list › Name to show, First name
walk: small-phone+large-text: Settings › Contact list › Import contacts from a file
walk: small-phone+large-text: Settings › Contact list › Scan a business card or sign
walk: small-phone+large-text: Settings › Contact list › Download what scanning needs on Wi-Fi only
walk: small-phone+large-text: Settings › Contact list › Merge duplicate contacts
walk: small-phone+large-text: Settings › Contact list › My card
walk: small-phone+large-text: Settings › Contact list › Show private contacts
walk: small-phone+large-text: Settings › Contact list › Start names with surname
walk: small-phone+large-text: Settings › Contact list › Format phone numbers
walk: small-phone+large-text: Settings › Contact list › Only contacts with numbers
walk: small-phone+large-text: Settings › Contact list › Show contact photos
walk: small-phone+large-text: Settings › Contact list › Show numbers in the list
walk: small-phone+large-text: Settings › Contact list › Remind me about important dates
walk: small-phone+large-text: Settings › Contact list › A week before
walk: small-phone+large-text: Settings › Contact list › On the day
walk: small-phone+large-text: Settings › Contact list › At, 9:00 am
walk: small-phone+large-text: Settings › Contact list › Remind me for, Favourites and family
walk: small-phone+large-text: Settings › Contact list › Gift ideas
walk: small-phone+large-text: Settings › Contact list › Emergency contacts
walk: small-phone+large-text: Settings › Contact list › Emergency contacts › Emergency information on your phone
walk: small-phone+large-text: Settings › Contact list › People to check in on
walk: small-phone+large-text: Settings › Contact list › Birthdays in Plenty Calendar
walk: small-phone+large-text: Settings › Contact list › Find duplicates
walk: small-phone+large-text: Settings › Contact list › Tidy up
walk: small-phone+large-text: Settings › Contact list › Tidy up › More options
walk: small-phone+large-text: Settings › Contact list › Suggest at the top of Contacts
walk: small-phone+large-text: Settings › Permissions
walk: small-phone+large-text: Settings › Permissions › Contacts, Not allowed
walk: small-phone+large-text: Settings › Permissions › Phone, Not allowed
walk: small-phone+large-text: Settings › Permissions › Texts, Not allowed
walk: small-phone+large-text: Settings › Permissions › Notifications, Allowed
walk: small-phone+large-text: Settings › Permissions › Nearby devices, Not allowed
walk: small-phone+large-text: Settings › Permissions › App permissions
walk: small-phone+large-text: Settings › Format
walk: small-phone+large-text: Settings › Format › Date format, Use device default (31/12/2026)
walk: small-phone+large-text: Settings › Format › Time format, Use device default (12-hour)
looks at the screen: 1187; shard 5 of 5 walked 4 of the 24 top-level Settings rows it saw
44 screenshots, 0 problems: out/report.md
```
