# screens-talk-0249-phone-small-phone: failure

- commit: daf3661873235f58e69b363d3901b09e7ec74464
- ref: talk-0249
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51843727619
- pictures: in the run's downloads (14 days)
- time: 2026-12-25T22:12:03Z

## Errors
```
PROBLEM: small-phone: small-phone: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 052.png)
walk: small-phone: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: small-phone: Settings › Contacts › People to check in on
walk: small-phone: Settings › Contacts › Birthdays in Plenty Calendar
PROBLEM: small-phone: small-phone: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Birthdays in Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 055.png)
PROBLEM: small-phone: small-phone: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 056.png)
walk: small-phone: Settings › Contacts › Find duplicates
walk: small-phone: Settings › Accounts
walk: small-phone: Settings › Accounts › This phone, 0 shown
walk: small-phone: Settings › Accounts › This phone, Hidden
```
## End of the log
```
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
walk: small-phone: Settings › Recycle bin
walk: small-phone: Settings › Recycle bin › Use the recycle bin
walk: small-phone: Settings › Tabs
walk: small-phone: Settings › Tabs › Show the Calls tab
walk: small-phone: Settings › Tabs › Show the Contacts tab
walk: small-phone: Settings › Tabs › Open on, The tab used last
walk: small-phone: Settings › Calls and dialpad
walk: small-phone: Settings › Calls and dialpad › Show "Needs you"
walk: small-phone: Settings › Calls and dialpad › Group calls from the same person
walk: small-phone: Settings › Calls and dialpad › Ask before calling
walk: small-phone: Settings › Calls and dialpad › Turn the screen off at your ear
walk: small-phone: Settings › Calls and dialpad › Tap to answer
walk: small-phone: Settings › Calls and dialpad › Incoming calls full screen
walk: small-phone: Settings › Calls and dialpad › Speed dial
walk: small-phone: Settings › Calls and dialpad › Speed dial › Set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 2, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 3, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 4, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 5, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 6, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 7, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 8, Not set
walk: small-phone: Settings › Calls and dialpad › Speed dial › 9, Not set
walk: small-phone: Settings › Calls and dialpad › Open the dialpad when the app opens
walk: small-phone: Settings › Calls and dialpad › Hide dialpad numbers
walk: small-phone: Settings › Calls and dialpad › Vibrate on key press
walk: small-phone: Settings › Calls and dialpad › Key tones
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
PROBLEM: small-phone: small-phone: Settings › Contacts › Emergency contacts: Your phone's emergency information: its last line is one word alone ('information'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 052.png)
walk: small-phone: Settings › Contacts › Emergency contacts › Your phone's emergency information
walk: small-phone: Settings › Contacts › People to check in on
walk: small-phone: Settings › Contacts › Birthdays in Plenty Calendar
PROBLEM: small-phone: small-phone: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Birthdays in Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 055.png)
PROBLEM: small-phone: small-phone: Settings › Contacts › Birthdays in Plenty Calendar (over the page): Get Plenty Calendar: its last line is one word alone ('Calendar'); keep the last two words together (plenty_ui::words::no_lone_word) or reword it (picture 056.png)
walk: small-phone: Settings › Contacts › Find duplicates
walk: small-phone: Settings › Accounts
walk: small-phone: Settings › Accounts › This phone, 0 shown
walk: small-phone: Settings › Accounts › This phone, Hidden
walk: small-phone: Settings › Accounts › New contacts go to, This phone
walk: small-phone: Settings › Make it yours
walk: small-phone: Settings › Make it yours › Theme, True black
walk: small-phone: Settings › Make it yours › App colour
walk: small-phone: Settings › Make it yours › Accent
walk: small-phone: Settings › Make it yours › Same colours in every Plenty app
walk: small-phone: Settings › Make it yours › Style, Plenty
walk: small-phone: Settings › Make it yours › Corners, Round
walk: small-phone: Settings › Make it yours › Spacing, Normal
walk: small-phone: Settings › Make it yours › Names under the tabs, Always
walk: small-phone: Settings › Language and region
walk: small-phone: Settings › Language and region › Language, English
```
