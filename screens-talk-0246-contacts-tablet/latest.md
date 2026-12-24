# screens-talk-0246-contacts-tablet: failure

- commit: 8552c1ed6f630ae60e966c4ea2e40bf7aeb3f267
- ref: talk-0246
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51616309650
- pictures: in the run's downloads (14 days)
- time: 2026-12-24T18:06:08Z

## Errors
```
PROBLEM: tablet: Settings › Your data › Select all: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 015.png)
walk: tablet: Settings › Your data › Select none
walk: tablet: Settings › Your data › Choose what to import
walk: tablet: Settings › Your data › Choose what to import
PROBLEM: tablet: Settings › Your data › Choose what to import: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 017.png)
walk: tablet: Settings › Your data › Transfer between devices
walk: tablet: Settings › Your data › Transfer between devices
PROBLEM: tablet: Settings › Your data › Transfer between devices: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 018.png)
walk: tablet: Settings › Your data › What's stored
walk: tablet: Settings › Your data › What's stored
PROBLEM: tablet: Settings › Your data › What's stored: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 019.png)
(rows of Your data not walked: its last look kept as shots/019-end-Your-data.xml)
walk: tablet: Settings › Recycle bin
walk: tablet: Settings › Recycle bin › Use the recycle bin
walk: tablet: Settings › Blocking and scams
--
PROBLEM: tablet: Settings › Your data › Export: seen, never walked (picture 043.png)
looks at the screen: 812; shard 1 of 2 walked 9 of the 18 top-level Settings rows it saw
43 screenshots, 5 problems: out/report.md
Every problem found (5, each printed as PROBLEM when found):
  1. tablet: Settings › Your data › Select all: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 015.png)
  2. tablet: Settings › Your data › Choose what to import: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 017.png)
  3. tablet: Settings › Your data › Transfer between devices: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 018.png)
  4. tablet: Settings › Your data › What's stored: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 019.png)
```
## End of the log
```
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798127026408.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 48s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: tablet: Settings › Other ways to sync
walk: tablet: Settings › Other ways to sync › Sync with another device, Off
walk: tablet: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: tablet: Settings › Backups
walk: tablet: Settings › Backups › Backup folder, Not chosen
walk: tablet: Settings › Backups › How often, Off
walk: tablet: Settings › Backups › Keep, The newest 7
walk: tablet: Settings › Backups › Password for backups
walk: tablet: Settings › Backups › Back up now, Never
walk: tablet: Settings › Contacts
walk: tablet: Settings › Contacts › Tapping a contact, Opens their page
walk: tablet: Settings › Contacts › Use nickname first
walk: tablet: Settings › Contacts › Name to show, First name
walk: tablet: Settings › Contacts › Import contacts from a file
walk: tablet: Settings › Contacts › Merge duplicate contacts
walk: tablet: Settings › Contacts › Show private contacts
walk: tablet: Settings › Contacts › Start names with surname
walk: tablet: Settings › Contacts › Format phone numbers
walk: tablet: Settings › Contacts › Only contacts with numbers
walk: tablet: Settings › Contacts › Show contact photos
walk: tablet: Settings › Contacts › Show numbers in the list
walk: tablet: Settings › Contacts › Emergency contacts
walk: tablet: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: tablet: Settings › Contacts › Birthdays in Plenty Calendar
walk: tablet: Settings › Contacts › Find duplicates
walk: tablet: Settings › Accounts
walk: tablet: Settings › Accounts › This phone, 0 shown
walk: tablet: Settings › Accounts › This phone, Hidden
walk: tablet: Settings › Accounts › New contacts go to, This phone
walk: tablet: Settings › Permissions
walk: tablet: Settings › Permissions › Contacts, Not allowed
walk: tablet: Settings › Permissions › Notifications, Allowed
walk: tablet: Settings › Permissions › App permissions
walk: tablet: Settings › Accessibility
walk: tablet: Settings › Accessibility › Text size, Normal
walk: tablet: Settings › Accessibility › Bold text. Heavier letters everywhere, easier to read.
walk: tablet: Settings › Accessibility › Bold text
walk: tablet: Settings › Accessibility › High contrast
walk: tablet: Settings › Accessibility › Easier reading spacing. More space between letters and lines. Can help with dyslexia.
walk: tablet: Settings › Accessibility › Easier reading spacing
walk: tablet: Settings › Accessibility › Show ticks on switches
walk: tablet: Settings › Accessibility › Bigger buttons. Every button, tab and row at least finger-sized.
walk: tablet: Settings › Accessibility › Bigger buttons
walk: tablet: Settings › Accessibility › No swiping. Nothing happens by swiping; use the buttons instead.
walk: tablet: Settings › Accessibility › No swiping
walk: tablet: Settings › Accessibility › Less motion
walk: tablet: Settings › Accessibility › Messages stay longer. Short messages at the bottom of the screen stay longer.
walk: tablet: Settings › Accessibility › Messages stay longer
walk: tablet: Settings › Accessibility › Phone's accessibility settings
walk: tablet: Settings › Format
walk: tablet: Settings › Format › Date format, Region default: 24/12/2026
walk: tablet: Settings › Format › Time format, Region default: 12-hour
walk: tablet: Settings › Help
walk: tablet: Settings › Help › How do I make Talk my phone and texting app?
walk: tablet: Settings › Help › Where are my calls, texts and contacts?
walk: tablet: Settings › Help › Is it really free? What's the catch?
walk: tablet: Settings › Help › Do I need a server or an account?
walk: tablet: Settings › Help › How do I keep my things safe?
walk: tablet: Settings › Help › How do I get updates?
walk: tablet: Settings › Help › More help on the web
walk: tablet: Settings › Plenty Software
looks at the screen: 982; shard 2 of 2 walked 9 of the 18 top-level Settings rows it saw
60 screenshots, 0 problems: out/report.md
```
