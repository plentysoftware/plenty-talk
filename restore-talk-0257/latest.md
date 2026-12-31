# restore-talk-0257: failure

- commit: 6561d7b405544e10ac61c6b269334afb63e92c1b
- ref: talk-0257
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/53036106400
- pictures: in the run's downloads (14 days)
- time: 2026-12-31T21:05:17Z

## Errors
```
PROBLEM: the joined screen didn't say what's waiting within 3 minutes of the join
PROBLEM: Settings › Plenty Connect didn't say what's waiting after Got it
before the roles: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
gave 2 roles and 10 permissions
after the roles (187 s): contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
PROBLEM: not everything came in once within 180 s: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
after another round: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
PROBLEM: after another round, not each once: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
first open again: data cleared, roles back with {'android.app.role.DIALER': 'com.google.android.dialer', 'android.app.role.SMS': 'com.google.android.apps.messaging'}
default-app step: tapped 'Make it my phone and texting\xa0app'
Android's questions on first open: ['Set Plenty Talk as your default phone app?', 'Set Plenty Talk as your default SMS app?']
after the default-app step, held: {'android.app.role.DIALER': True, 'android.app.role.SMS': True}
```
## End of the log
```
> Task :app:mergePhoneDebugNativeLibs

> Task :app:stripPhoneDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libc++_shared.so, libocrs.so, libplenty_talk.so, librten.so. Run with --info option to learn more.

> Task :app:validateSigningPhoneDebug
> Task :app:writePhoneDebugAppMetadata
> Task :app:writePhoneDebugSigningConfigVersions

> Task :app:packagePhoneDebug
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createPhoneDebugApkListingFileRedirect
> Task :app:assemblePhoneDebug
> Task :app:preTalkDebugBuild UP-TO-DATE
> Task :app:mergeTalkDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateTalkDebugResValues
> Task :app:generateTalkDebugResources
> Task :app:packageTalkDebugResources
> Task :app:processTalkDebugNavigationResources
> Task :app:parseTalkDebugLocalResources
> Task :app:generateTalkDebugRFile
> Task :app:compileTalkDebugKotlin NO-SOURCE
> Task :app:javaPreCompileTalkDebug
> Task :app:compileTalkDebugJavaWithJavac
> Task :app:generateTalkDebugAssets UP-TO-DATE
> Task :app:mergeTalkDebugAssets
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1798750453352.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 53s
172 actionable tasks: 172 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
screenshots allowed (shared_prefs/Prefs.xml)
roles before: {'android.app.role.DIALER': 'com.google.android.dialer', 'android.app.role.SMS': 'com.google.android.apps.messaging'}
sent: 7 records in contacts, calls, texts
tapped Join
PROBLEM: the joined screen didn't say what's waiting within 3 minutes of the join
PROBLEM: Settings › Plenty Connect didn't say what's waiting after Got it
before the roles: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
gave 2 roles and 10 permissions
after the roles (187 s): contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
PROBLEM: not everything came in once within 180 s: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
after another round: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
PROBLEM: after another round, not each once: contacts Mo Restoreby×0, Kit Restoreby×0; calls 0400700201@1797757200000×0, 0400700202@1797760800000×0; texts Restore check: are you home?×0, Restore check: back at six×0, Restore check: ladder please×0
first open again: data cleared, roles back with {'android.app.role.DIALER': 'com.google.android.dialer', 'android.app.role.SMS': 'com.google.android.apps.messaging'}
default-app step: tapped 'Make it my phone and texting\xa0app'
Android's questions on first open: ['Set Plenty Talk as your default phone app?', 'Set Plenty Talk as your default SMS app?']
after the default-app step, held: {'android.app.role.DIALER': True, 'android.app.role.SMS': True}
restore check: failed
```
