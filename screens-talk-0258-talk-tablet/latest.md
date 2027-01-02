# screens-talk-0258-talk-tablet: failure

- commit: 98a8ba94abb3dac940982d26ddc91e4616c229d1
- ref: talk-0258
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/53241815944
- pictures: in the run's downloads (14 days)
- time: 2027-01-02T06:41:18Z

## Errors
```
PROBLEM: tablet: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 047.png)
walk: tablet: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,
walk: tablet: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,
PROBLEM: tablet: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 048.png)
walk: tablet: Settings › Texts › Archived conversations
walk: tablet: Settings › Texts › Scheduled texts
walk: tablet: Settings › Texts › Group names
walk: tablet: Settings › Texts › Keep chats archived
--
Every problem found (2, each printed as PROBLEM when found):
  1. tablet: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 047.png)
  2. tablet: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 048.png)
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
walk: tablet: Settings › Texts
walk: tablet: Settings › Texts › Show character count
walk: tablet: Settings › Texts › Use simple characters
walk: tablet: Settings › Texts › Enter key sends
walk: tablet: Settings › Texts › Delivery reports
walk: tablet: Settings › Texts › Send long texts as picture messages
walk: tablet: Settings › Texts › Send group texts as picture messages
walk: tablet: Settings › Texts › As big as my carrier allows
walk: tablet: Settings › Texts › Message preview, First line
walk: tablet: Settings › Texts › Order of conversations, Unread first
walk: tablet: Settings › Texts › On the lock screen, Everything (as the phone's own setting allows)
walk: tablet: Settings › Texts › Copy button for codes
walk: tablet: Settings › Texts › Tidy away codes after a day
walk: tablet: Settings › Texts › Offer quick replies
walk: tablet: Settings › Texts › Quick replies
walk: tablet: Settings › Texts › Quick replies › Add
walk: tablet: Settings › Texts › Quick replies › On my way,
walk: tablet: Settings › Texts › Quick replies › Move down
walk: tablet: Settings › Texts › Quick replies › Running late, be there soon,
walk: tablet: Settings › Texts › Quick replies › Move up
walk: tablet: Settings › Texts › Quick replies › Sounds good,
walk: tablet: Settings › Texts › Quick replies › Thanks!,
walk: tablet: Settings › Texts › Type @ and a name to send a contact
walk: tablet: Settings › Texts › Type : and a word for emoji
walk: tablet: Settings › Texts › Type / for snippets
walk: tablet: Settings › Texts › Snippets
walk: tablet: Settings › Texts › Snippets › Add
walk: tablet: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,
walk: tablet: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,
PROBLEM: tablet: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 047.png)
walk: tablet: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,
walk: tablet: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,
PROBLEM: tablet: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 048.png)
walk: tablet: Settings › Texts › Archived conversations
walk: tablet: Settings › Texts › Scheduled texts
walk: tablet: Settings › Texts › Group names
walk: tablet: Settings › Texts › Keep chats archived
walk: tablet: Settings › Texts › Use the recycle bin
walk: tablet: Settings › Send my settings
walk: tablet: Settings › Send my settings › A file. Share it, or keep it in your files
walk: tablet: Settings › Send my settings › Calls and the dial pad. How calls ring, the dial pad and statistics
walk: tablet: Settings › Send my settings › Texts. Sending, delivery reports and quick replies
walk: tablet: Settings › Send my settings › Contacts and the app. The contact list, names and tabs
walk: tablet: Settings › Send my settings › Privacy and safety. Scam checks and link previews. Never your PIN
walk: tablet: Settings › Send my settings › Copy 3 groups
walk: tablet: Settings › Notifications
walk: tablet: Settings › Notifications › Sounds for people and groups
walk: tablet: Settings › Notifications › Muted conversations
walk: tablet: Settings › Notifications › Notification settings
looks at the screen: 1129; shard 4 of 4 walked 5 of the 24 top-level Settings rows it saw
61 screenshots, 2 problems: out/report.md
Every problem found (2, each printed as PROBLEM when found):
  1. tablet: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 047.png)
  2. tablet: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 048.png)
```
