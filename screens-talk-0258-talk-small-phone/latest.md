# screens-talk-0258-talk-small-phone: failure

- commit: 98a8ba94abb3dac940982d26ddc91e4616c229d1
- ref: talk-0258
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/53241815944
- pictures: in the run's downloads (14 days)
- time: 2027-01-02T06:41:02Z

## Errors
```
PROBLEM: small-phone: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 047.png)
walk: small-phone: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,
walk: small-phone: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,
PROBLEM: small-phone: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 048.png)
walk: small-phone: Settings › Texts › Archived conversations
walk: small-phone: Settings › Texts › Scheduled texts
walk: small-phone: Settings › Texts › Group names
walk: small-phone: Settings › Texts › Keep chats archived
--
Every problem found (2, each printed as PROBLEM when found):
  1. small-phone: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 047.png)
  2. small-phone: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 048.png)
```
## End of the log
```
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
walk: small-phone: Settings › Backups
walk: small-phone: Settings › Backups › Backup folder, Not chosen
walk: small-phone: Settings › Backups › How often, Off
walk: small-phone: Settings › Backups › Keep, The newest 7
walk: small-phone: Settings › Backups › Password for backups
walk: small-phone: Settings › Backups › Back up now, Never
walk: small-phone: Settings › Texts
walk: small-phone: Settings › Texts › Show character count
walk: small-phone: Settings › Texts › Use simple characters
walk: small-phone: Settings › Texts › Enter key sends
walk: small-phone: Settings › Texts › Delivery reports
walk: small-phone: Settings › Texts › Send long texts as picture messages
walk: small-phone: Settings › Texts › Send group texts as picture messages
walk: small-phone: Settings › Texts › As big as my carrier allows
walk: small-phone: Settings › Texts › Message preview, First line
walk: small-phone: Settings › Texts › Order of conversations, Unread first
walk: small-phone: Settings › Texts › On the lock screen, Everything (as the phone's own setting allows)
walk: small-phone: Settings › Texts › Copy button for codes
walk: small-phone: Settings › Texts › Tidy away codes after a day
walk: small-phone: Settings › Texts › Offer quick replies
walk: small-phone: Settings › Texts › Quick replies
walk: small-phone: Settings › Texts › Quick replies › Add
walk: small-phone: Settings › Texts › Quick replies › On my way,
walk: small-phone: Settings › Texts › Quick replies › Running late, be there soon,
walk: small-phone: Settings › Texts › Quick replies › Move down
walk: small-phone: Settings › Texts › Quick replies › Move up
walk: small-phone: Settings › Texts › Quick replies › Sounds good,
walk: small-phone: Settings › Texts › Quick replies › Thanks!,
walk: small-phone: Settings › Texts › Type @ and a name to send a contact
walk: small-phone: Settings › Texts › Type : and a word for emoji
walk: small-phone: Settings › Texts › Type / for snippets
walk: small-phone: Settings › Texts › Snippets
walk: small-phone: Settings › Texts › Snippets › Add
walk: small-phone: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,
walk: small-phone: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,
PROBLEM: small-phone: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 047.png)
walk: small-phone: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,
walk: small-phone: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,
PROBLEM: small-phone: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 048.png)
walk: small-phone: Settings › Texts › Archived conversations
walk: small-phone: Settings › Texts › Scheduled texts
walk: small-phone: Settings › Texts › Group names
walk: small-phone: Settings › Texts › Keep chats archived
walk: small-phone: Settings › Texts › Use the recycle bin
walk: small-phone: Settings › Send my settings
walk: small-phone: Settings › Send my settings › A file. Share it, or keep it in your files
walk: small-phone: Settings › Send my settings › Calls and the dial pad. How calls ring, the dial pad and statistics
walk: small-phone: Settings › Send my settings › Texts. Sending, delivery reports and quick replies
walk: small-phone: Settings › Send my settings › Contacts and the app. The contact list, names and tabs
walk: small-phone: Settings › Send my settings › Privacy and safety. Scam checks and link previews. Never your PIN
walk: small-phone: Settings › Send my settings › Privacy and safety. Scam checks and link previews. Never your PIN
walk: small-phone: Settings › Send my settings › Copy 3 groups
walk: small-phone: Settings › Notifications
walk: small-phone: Settings › Notifications › Sounds for people and groups
walk: small-phone: Settings › Notifications › Muted conversations
walk: small-phone: Settings › Notifications › Notification settings
looks at the screen: 1313; shard 4 of 4 walked 5 of the 24 top-level Settings rows it saw
61 screenshots, 2 problems: out/report.md
Every problem found (2, each printed as PROBLEM when found):
  1. small-phone: Settings › Texts › Snippets › Running about 10 minutes late, sorry!,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 047.png)
  2. small-phone: Settings › Texts › Snippets › Our address is 1 Example Street, Sampletown,: did nothing twice (tapped, then the list moved and tapped again: nothing changed on screen either time; Android's Button) (picture 048.png)
```
