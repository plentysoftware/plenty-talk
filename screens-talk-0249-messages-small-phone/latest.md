# screens-talk-0249-messages-small-phone: failure

- commit: daf3661873235f58e69b363d3901b09e7ec74464
- ref: talk-0249
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51843727619
- pictures: in the run's downloads (14 days)
- time: 2026-12-25T22:12:51Z

## Errors
```
PROBLEM: small-phone: small-phone: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 033.png)
walk: small-phone: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: small-phone: Settings › Contacts › People to check in on
walk: small-phone: Settings › Contacts › Birthdays in Plenty Calendar
PROBLEM: small-phone: small-phone: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Birthdays in Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 036.png)
PROBLEM: small-phone: small-phone: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 037.png)
walk: small-phone: Settings › Contacts › Find duplicates
walk: small-phone: Settings › Accounts
walk: small-phone: Settings › Accounts › This phone, 0 shown
walk: small-phone: Settings › Accounts › This phone, Hidden
--
Every problem found (3, each printed as PROBLEM when found):
  1. small-phone: small-phone: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 033.png)
  2. small-phone: small-phone: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Birthdays in Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 036.png)
  3. small-phone: small-phone: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 037.png)
=== shard 2 of 2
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798230858719.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 1m
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
walk: small-phone: Settings › Other ways to sync
walk: small-phone: Settings › Other ways to sync › Sync with another device, Off
walk: small-phone: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: small-phone: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: small-phone: Settings › Tabs
walk: small-phone: Settings › Tabs › Show the Messages tab
walk: small-phone: Settings › Tabs › Show the Contacts tab
walk: small-phone: Settings › Tabs › Open on, The tab used last
walk: small-phone: Settings › Messages
walk: small-phone: Settings › Messages › Show character count
walk: small-phone: Settings › Messages › Use simple characters
walk: small-phone: Settings › Messages › Enter key sends
walk: small-phone: Settings › Messages › Delivery reports
walk: small-phone: Settings › Messages › Send long texts as picture messages
walk: small-phone: Settings › Messages › Send group texts as picture messages
walk: small-phone: Settings › Messages › As big as my carrier allows
walk: small-phone: Settings › Messages › Message preview, First line
walk: small-phone: Settings › Messages › On the lock screen, Everything (as the phone's own setting allows)
walk: small-phone: Settings › Messages › Copy button for codes
walk: small-phone: Settings › Messages › Tidy away codes after a day
walk: small-phone: Settings › Messages › Offer quick replies
walk: small-phone: Settings › Messages › Quick replies
walk: small-phone: Settings › Messages › Quick replies › Add
walk: small-phone: Settings › Messages › Quick replies › On my way,
walk: small-phone: Settings › Messages › Quick replies › Running late, be there soon,
walk: small-phone: Settings › Messages › Quick replies › Move down
walk: small-phone: Settings › Messages › Quick replies › Move up
walk: small-phone: Settings › Messages › Quick replies › Sounds good,
walk: small-phone: Settings › Messages › Quick replies › Thanks!,
walk: small-phone: Settings › Messages › Archived conversations
walk: small-phone: Settings › Messages › Keep chats archived
walk: small-phone: Settings › Messages › Use the recycle bin
walk: small-phone: Settings › Blocking and scams
walk: small-phone: Settings › Blocking and scams › Blocked numbers
walk: small-phone: Settings › Blocking and scams › Import blocked numbers
walk: small-phone: Settings › Blocking and scams › Blocked words
walk: small-phone: Settings › Blocking and scams › Blocked words › Block
walk: small-phone: Settings › Blocking and scams › Block numbers not in contacts
walk: small-phone: Settings › Blocking and scams › Block hidden numbers
walk: small-phone: Settings › Blocking and scams › Check calls and texts for scams
walk: small-phone: Settings › Blocking and scams › Send scam numbers to voicemail
walk: small-phone: Settings › Notifications
walk: small-phone: Settings › Notifications › Sounds for people and groups
walk: small-phone: Settings › Notifications › Muted conversations
walk: small-phone: Settings › Notifications › Notification settings
walk: small-phone: Settings › Permissions
walk: small-phone: Settings › Permissions › Contacts, Not allowed
walk: small-phone: Settings › Permissions › Texts, Not allowed
walk: small-phone: Settings › Permissions › Notifications, Allowed
walk: small-phone: Settings › Permissions › App permissions
walk: small-phone: Settings › Make it yours
walk: small-phone: Settings › Make it yours › Theme, True black
walk: small-phone: Settings › Make it yours › App colour
walk: small-phone: Settings › Make it yours › Accent
walk: small-phone: Settings › Make it yours › Same colours in every Plenty app
walk: small-phone: Settings › Make it yours › Style, Plenty
walk: small-phone: Settings › Make it yours › Corners, Round
walk: small-phone: Settings › Make it yours › Spacing, Normal
walk: small-phone: Settings › Make it yours › Names under the tabs, Always
```
