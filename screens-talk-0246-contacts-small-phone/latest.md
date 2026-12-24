# screens-talk-0246-contacts-small-phone: failure

- commit: 8552c1ed6f630ae60e966c4ea2e40bf7aeb3f267
- ref: talk-0246
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51616309650
- pictures: in the run's downloads (14 days)
- time: 2026-12-24T18:05:23Z

## Errors
```
PROBLEM: small-phone: Settings › Your data › Select all: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 015.png)
walk: small-phone: Settings › Your data › Select none
walk: small-phone: Settings › Your data › Choose what to import
walk: small-phone: Settings › Your data › Choose what to import
PROBLEM: small-phone: Settings › Your data › Choose what to import: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 017.png)
walk: small-phone: Settings › Your data › Transfer between devices
walk: small-phone: Settings › Your data › Transfer between devices
PROBLEM: small-phone: Settings › Your data › Transfer between devices: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 018.png)
walk: small-phone: Settings › Your data › What's stored
walk: small-phone: Settings › Your data › What's stored
PROBLEM: small-phone: Settings › Your data › What's stored: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 019.png)
(rows of Your data not walked: its last look kept as shots/019-end-Your-data.xml)
walk: small-phone: Settings › Recycle bin
walk: small-phone: Settings › Recycle bin › Use the recycle bin
walk: small-phone: Settings › Blocking and scams
--
PROBLEM: small-phone: Settings › Your data › Export: seen, never walked (picture 043.png)
looks at the screen: 929; shard 1 of 2 walked 9 of the 18 top-level Settings rows it saw
43 screenshots, 5 problems: out/report.md
Every problem found (5, each printed as PROBLEM when found):
  1. small-phone: Settings › Your data › Select all: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 015.png)
  2. small-phone: Settings › Your data › Choose what to import: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 017.png)
  3. small-phone: Settings › Your data › Transfer between devices: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 018.png)
  4. small-phone: Settings › Your data › What's stored: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 019.png)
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
walk: small-phone: Settings › Other ways to sync
walk: small-phone: Settings › Other ways to sync › Sync with another device, Off
walk: small-phone: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: small-phone: Settings › Backups
walk: small-phone: Settings › Backups › Backup folder, Not chosen
walk: small-phone: Settings › Backups › How often, Off
walk: small-phone: Settings › Backups › Keep, The newest 7
walk: small-phone: Settings › Backups › Password for backups
walk: small-phone: Settings › Backups › Back up now, Never
walk: small-phone: Settings › Contacts
walk: small-phone: Settings › Contacts › Tapping a contact, Opens their page
walk: small-phone: Settings › Contacts › Use nickname first
walk: small-phone: Settings › Contacts › Name to show, First name
walk: small-phone: Settings › Contacts › Import contacts from a file
walk: small-phone: Settings › Contacts › Merge duplicate contacts
walk: small-phone: Settings › Contacts › Show private contacts
walk: small-phone: Settings › Contacts › Start names with surname
walk: small-phone: Settings › Contacts › Format phone numbers
walk: small-phone: Settings › Contacts › Only contacts with numbers
walk: small-phone: Settings › Contacts › Show contact photos
walk: small-phone: Settings › Contacts › Show numbers in the list
walk: small-phone: Settings › Contacts › Emergency contacts
walk: small-phone: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: small-phone: Settings › Contacts › Birthdays in Plenty Calendar
walk: small-phone: Settings › Contacts › Find duplicates
walk: small-phone: Settings › Accounts
walk: small-phone: Settings › Accounts › This phone, 0 shown
walk: small-phone: Settings › Accounts › This phone, Hidden
walk: small-phone: Settings › Accounts › New contacts go to, This phone
walk: small-phone: Settings › Permissions
walk: small-phone: Settings › Permissions › Contacts, Not allowed
walk: small-phone: Settings › Permissions › Notifications, Allowed
walk: small-phone: Settings › Permissions › App permissions
walk: small-phone: Settings › Accessibility
walk: small-phone: Settings › Accessibility › Text size, Normal
walk: small-phone: Settings › Accessibility › Bold text. Heavier letters everywhere, easier to read.
walk: small-phone: Settings › Accessibility › Bold text
walk: small-phone: Settings › Accessibility › High contrast
walk: small-phone: Settings › Accessibility › Easier reading spacing. More space between letters and lines. Can help with dyslexia.
walk: small-phone: Settings › Accessibility › Easier reading spacing
walk: small-phone: Settings › Accessibility › Show ticks on switches
walk: small-phone: Settings › Accessibility › Bigger buttons. Every button, tab and row at least finger-sized.
walk: small-phone: Settings › Accessibility › Bigger buttons
walk: small-phone: Settings › Accessibility › No swiping. Nothing happens by swiping; use the buttons instead.
walk: small-phone: Settings › Accessibility › No swiping
walk: small-phone: Settings › Accessibility › Less motion
walk: small-phone: Settings › Accessibility › Messages stay longer. Short messages at the bottom of the screen stay longer.
walk: small-phone: Settings › Accessibility › Messages stay longer
walk: small-phone: Settings › Accessibility › Phone's accessibility settings
walk: small-phone: Settings › Format
walk: small-phone: Settings › Format › Date format, Region default: 24/12/2026
walk: small-phone: Settings › Format › Time format, Region default: 12-hour
walk: small-phone: Settings › Help
walk: small-phone: Settings › Help › How do I make Talk my phone and texting app?
walk: small-phone: Settings › Help › Where are my calls, texts and contacts?
walk: small-phone: Settings › Help › Is it really free? What's the catch?
walk: small-phone: Settings › Help › Do I need a server or an account?
walk: small-phone: Settings › Help › How do I keep my things safe?
walk: small-phone: Settings › Help › How do I get updates?
walk: small-phone: Settings › Help › More help on the web
walk: small-phone: Settings › Plenty Software
looks at the screen: 1093; shard 2 of 2 walked 9 of the 18 top-level Settings rows it saw
60 screenshots, 0 problems: out/report.md
```
