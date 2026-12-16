# screens-rust: failure

- commit: 04098ada5e341d2adbf84d999cb18fc3b570ec88
- ref: rust
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/49878444765
- time: 2026-12-16T19:08:08Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:packagePhoneDebug' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing com.android.build.gradle.tasks.PackageAndroidArtifact$IncrementalSplitterRunnable
   > java.util.concurrent.ExecutionException: java.lang.OutOfMemoryError: Java heap space

* Try:
```
## End of the log
```
> Task :app:processMessagesDebugManifest
> Task :app:mergeMessagesDebugResources
> Task :app:mergeMessagesDebugJniLibFolders
> Task :app:processMessagesDebugManifestForPackage
> Task :app:validateSigningMessagesDebug
> Task :app:writeMessagesDebugAppMetadata
> Task :app:writeMessagesDebugSigningConfigVersions
> Task :app:prePhoneDebugBuild UP-TO-DATE
> Task :app:mergePhoneDebugNativeDebugMetadata NO-SOURCE
> Task :app:generatePhoneDebugResValues
> Task :app:generatePhoneDebugResources
> Task :app:packagePhoneDebugResources
> Task :app:mergeMessagesDebugNativeLibs
> Task :app:processPhoneDebugNavigationResources
> Task :app:parsePhoneDebugLocalResources
> Task :app:generatePhoneDebugRFile
> Task :app:compilePhoneDebugKotlin NO-SOURCE

> Task :app:stripMessagesDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libplenty_talk.so. Run with --info option to learn more.

> Task :app:javaPreCompilePhoneDebug
> Task :app:compilePhoneDebugJavaWithJavac NO-SOURCE
> Task :app:generatePhoneDebugAssets UP-TO-DATE
> Task :app:mergePhoneDebugAssets
> Task :app:compressPhoneDebugAssets
> Task :app:processMessagesDebugResources
> Task :app:generatePhoneDebugGlobalSynthetics
> Task :app:mergeExtDexMessagesDebug
> Task :app:dexBuilderMessagesDebug
> Task :app:desugarPhoneDebugFileDependencies
> Task :app:checkPhoneDebugDuplicateClasses
> Task :app:compressPhoneDebugJavaRes NO-SOURCE
> Task :app:mergeProjectDexMessagesDebug
> Task :app:mergePhoneDebugJavaResource
> Task :app:checkPhoneDebugAarMetadata
> Task :app:mapPhoneDebugSourceSetPaths
> Task :app:compilePhoneDebugNavigationResources
> Task :app:mergeLibDexPhoneDebug
> Task :app:createPhoneDebugCompatibleScreenManifests
> Task :app:extractDeepLinksPhoneDebug

> Task :app:processPhoneDebugMainManifest
/home/runner/work/plenty-talk/plenty-talk/android/app/src/main/AndroidManifest.xml:38:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:packageMessagesDebug
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createMessagesDebugApkListingFileRedirect
> Task :app:assembleMessagesDebug
> Task :app:mergePhoneDebugResources
> Task :app:processPhoneDebugManifest
> Task :app:mergePhoneDebugJniLibFolders
> Task :app:processPhoneDebugManifestForPackage
> Task :app:validateSigningPhoneDebug
> Task :app:writePhoneDebugAppMetadata
> Task :app:writePhoneDebugSigningConfigVersions
> Task :app:preTalkDebugBuild UP-TO-DATE
> Task :app:mergeTalkDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateTalkDebugResValues
> Task :app:mergePhoneDebugNativeLibs
> Task :app:generateTalkDebugResources
> Task :app:packageTalkDebugResources
> Task :app:processTalkDebugNavigationResources

> Task :app:stripPhoneDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libplenty_talk.so. Run with --info option to learn more.

> Task :app:parseTalkDebugLocalResources
> Task :app:javaPreCompileTalkDebug
> Task :app:generateTalkDebugAssets UP-TO-DATE
> Task :app:mergeExtDexPhoneDebug
> Task :app:generateTalkDebugRFile
> Task :app:mergeTalkDebugAssets
> Task :app:compileTalkDebugKotlin NO-SOURCE
> Task :app:compileTalkDebugJavaWithJavac NO-SOURCE
> Task :app:compressTalkDebugAssets
> Task :app:processPhoneDebugResources
> Task :app:generateTalkDebugGlobalSynthetics
> Task :app:dexBuilderPhoneDebug
> Task :app:checkTalkDebugDuplicateClasses
> Task :app:desugarTalkDebugFileDependencies
> Task :app:mergeProjectDexPhoneDebug

> Task :app:packagePhoneDebug
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:checkTalkDebugAarMetadata
> Task :app:mergeLibDexTalkDebug
> Task :app:packagePhoneDebug FAILED
> Task :app:mergeExtDexTalkDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797447839651.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:packagePhoneDebug' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing com.android.build.gradle.tasks.PackageAndroidArtifact$IncrementalSplitterRunnable
   > java.util.concurrent.ExecutionException: java.lang.OutOfMemoryError: Java heap space

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 1m 19s
136 actionable tasks: 136 executed
```
