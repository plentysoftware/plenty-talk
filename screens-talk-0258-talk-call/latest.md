# screens-talk-0258-talk-call: success

- commit: 98a8ba94abb3dac940982d26ddc91e4616c229d1
- ref: talk-0258
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/53241815944
- time: 2027-01-02T07:26:24Z

## Errors
```
```
## End of the log
```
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
walk: normal: Settings › Backups
walk: normal: Settings › Backups › Backup folder, Not chosen
walk: normal: Settings › Backups › How often, Off
walk: normal: Settings › Backups › Keep, The newest 7
walk: normal: Settings › Backups › Password for backups
walk: normal: Settings › Backups › Back up now, Never
walk: normal: Settings › Contact list
walk: normal: Settings › Contact list › Tapping a contact, Opens their page
walk: normal: Settings › Contact list › Use nickname first
walk: normal: Settings › Contact list › Name to show, First name
walk: normal: Settings › Contact list › Also keep them in your phone's contacts list. Lets car kits, watches and other apps see your Plenty Connect contacts
walk: normal: Settings › Contact list › Also keep them in your phone's contacts list
walk: normal: Settings › Contact list › Import contacts from a file
walk: normal: Settings › Contact list › Scan a business card or sign
walk: normal: Settings › Contact list › Download what scanning needs on Wi-Fi only
walk: normal: Settings › Contact list › Merge duplicate contacts
walk: normal: Settings › Contact list › My card
walk: normal: Settings › Contact list › Start names with surname
walk: normal: Settings › Contact list › Format phone numbers
walk: normal: Settings › Contact list › Only contacts with numbers
walk: normal: Settings › Contact list › Show contact photos
walk: normal: Settings › Contact list › Show numbers in the list
walk: normal: Settings › Contact list › Remind me about important dates
walk: normal: Settings › Contact list › A week before
walk: normal: Settings › Contact list › On the day
walk: normal: Settings › Contact list › At, 9:00 am
walk: normal: Settings › Contact list › Remind me for, Favourites and family
walk: normal: Settings › Contact list › Gift ideas
walk: normal: Settings › Contact list › Emergency contacts
walk: normal: Settings › Contact list › Emergency contacts › Emergency information on your phone
walk: normal: Settings › Contact list › People to check in on
walk: normal: Settings › Contact list › Birthdays in Plenty Calendar
walk: normal: Settings › Contact list › Find duplicates
walk: normal: Settings › Contact list › Tidy up
walk: normal: Settings › Contact list › Tidy up › More options
walk: normal: Settings › Contact list › Suggest at the top of Contacts
walk: normal: Settings › Permissions
walk: normal: Settings › Permissions › Contacts, Not allowed
walk: normal: Settings › Permissions › Phone, Not allowed
walk: normal: Settings › Permissions › Texts, Not allowed
walk: normal: Settings › Permissions › Notifications, Allowed
walk: normal: Settings › Permissions › Nearby devices, Not allowed
walk: normal: Settings › Permissions › App permissions
looks at the screen: 1042; shard 1 of 8 walked 3 of the 24 top-level Settings rows it saw
43 screenshots, 0 problems: out/report.md
OK
call step: call-ringing.png
OK
call step: call-on.png
call step: call-bar.png
OK
call step: the call bar went when the call ended
OK
call step: call-locked-ringing.png
OK
call step: a call that rang out while the phone was locked: the app went away (  mCurrentFocus=Window{8071456 u0 com.google.android.apps.nexuslauncher/com.google.android.apps.nexuslauncher.NexusLauncherActivity})
OK
OK
OK
call step: a call answered while the phone was locked, then hung up: the app went away (  mCurrentFocus=Window{8071456 u0 com.google.android.apps.nexuslauncher/com.google.android.apps.nexuslauncher.NexusLauncherActivity})
call step: done
```
