# screens-talk-0250-contacts-dark: failure

- commit: e16000d816d785760dd28ea17af21f6331975648
- ref: talk-0250
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52103574802
- pictures: in the run's downloads (14 days)
- time: 2026-12-27T13:25:44Z

## Errors
```
PROBLEM: dark: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 052.png)
looks at the screen: 1147; shard 3 of 3 walked 8 of the 18 top-level Settings rows it saw
52 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. dark: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 052.png)
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798372204364.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 45s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: dark: Settings › Other ways to sync
walk: dark: Settings › Other ways to sync › Sync with another device, Off
walk: dark: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: dark: Settings › Other ways to sync › Sync through a folder, Off
walk: dark: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: dark: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: dark: Settings › Contacts
walk: dark: Settings › Contacts › Tapping a contact, Opens their page
walk: dark: Settings › Contacts › Use nickname first
walk: dark: Settings › Contacts › Name to show, First name
walk: dark: Settings › Contacts › Import contacts from a file
walk: dark: Settings › Contacts › Merge duplicate contacts
walk: dark: Settings › Contacts › Show private contacts
walk: dark: Settings › Contacts › Start names with surname
walk: dark: Settings › Contacts › Format phone numbers
walk: dark: Settings › Contacts › Only contacts with numbers
walk: dark: Settings › Contacts › Show contact photos
walk: dark: Settings › Contacts › Show numbers in the list
walk: dark: Settings › Contacts › Emergency contacts
walk: dark: Settings › Contacts › Emergency contacts › Emergency information on your phone
walk: dark: Settings › Contacts › People to check in on
walk: dark: Settings › Contacts › Birthdays in Plenty Calendar
walk: dark: Settings › Contacts › Find duplicates
walk: dark: Settings › Blocking and scams
walk: dark: Settings › Blocking and scams › Blocked numbers
walk: dark: Settings › Blocking and scams › Import blocked numbers
walk: dark: Settings › Blocking and scams › Block numbers not in contacts
walk: dark: Settings › Blocking and scams › Block hidden numbers
walk: dark: Settings › Make it yours
walk: dark: Settings › Make it yours › Theme, True black
walk: dark: Settings › Make it yours › App colour
walk: dark: Settings › Make it yours › Accent
walk: dark: Settings › Make it yours › Same colours in every Plenty app
walk: dark: Settings › Make it yours › Style, Plenty
walk: dark: Settings › Make it yours › Corners, Round
walk: dark: Settings › Make it yours › Spacing, Normal
walk: dark: Settings › Privacy and security
walk: dark: Settings › Privacy and security › App lock, Off
walk: dark: Settings › Help
walk: dark: Settings › Help › How do I make Talk my phone and texting app?
walk: dark: Settings › Help › Where are my calls, texts and contacts?
walk: dark: Settings › Help › Is it really free? What's the catch?
walk: dark: Settings › Help › Do I need a server or an account?
walk: dark: Settings › Help › How do I keep my things safe?
walk: dark: Settings › Help › How do I get updates?
walk: dark: Settings › Help › More help on the web
walk: dark: Settings › About
walk: dark: Settings › About › App version, 0.25.0
walk: dark: Settings › About › Core version, 0.34.9
walk: dark: Settings › About › Made by, Plenty Software
walk: dark: Settings › About › What's new
walk: dark: Settings › About › Privacy
walk: dark: Settings › Plenty Software
PROBLEM: dark: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 052.png)
looks at the screen: 1147; shard 3 of 3 walked 8 of the 18 top-level Settings rows it saw
52 screenshots, 1 problems: out/report.md
Every problem found (1, each printed as PROBLEM when found):
  1. dark: Settings › Privacy and security › Hide from screenshots: seen, never walked (picture 052.png)
```
