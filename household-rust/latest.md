# household-rust: failure

- commit: 899226abc2b3a67bba2f6132f1857ec04096b9a0
- ref: rust
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/50001474150
- time: 2026-12-17T07:42:09Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:packagePhoneDebug' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing com.android.build.gradle.tasks.PackageAndroidArtifact$IncrementalSplitterRunnable

* Try:
> Run with --stacktrace option to get the stack trace.
```
## End of the log
```
> Task :app:javaPreCompileMessagesDebug
> Task :app:compileMessagesDebugJavaWithJavac NO-SOURCE
> Task :app:generateMessagesDebugAssets UP-TO-DATE
> Task :app:mergeMessagesDebugAssets
> Task :app:compressMessagesDebugAssets
> Task :app:generateMessagesDebugGlobalSynthetics
> Task :app:checkMessagesDebugDuplicateClasses
> Task :app:desugarMessagesDebugFileDependencies
> Task :app:mergeExtDexMessagesDebug
> Task :app:mergeLibDexMessagesDebug
> Task :app:compressMessagesDebugJavaRes NO-SOURCE
> Task :app:mergeMessagesDebugJavaResource
> Task :app:checkMessagesDebugAarMetadata
> Task :app:mapMessagesDebugSourceSetPaths
> Task :app:compileMessagesDebugNavigationResources
> Task :app:mergeMessagesDebugResources
> Task :app:createMessagesDebugCompatibleScreenManifests
> Task :app:extractDeepLinksMessagesDebug

> Task :app:processMessagesDebugMainManifest
/home/runner/work/plenty-talk/plenty-talk/android/app/src/main/AndroidManifest.xml:38:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processMessagesDebugManifest
> Task :app:processMessagesDebugManifestForPackage
> Task :app:processMessagesDebugResources
> Task :app:dexBuilderMessagesDebug
> Task :app:mergeProjectDexMessagesDebug
> Task :app:mergeMessagesDebugJniLibFolders
> Task :app:mergeMessagesDebugNativeLibs

> Task :app:stripMessagesDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libc++_shared.so, libplenty_talk.so. Run with --info option to learn more.

> Task :app:validateSigningMessagesDebug
> Task :app:writeMessagesDebugAppMetadata
> Task :app:writeMessagesDebugSigningConfigVersions

> Task :app:packageMessagesDebug
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createMessagesDebugApkListingFileRedirect
> Task :app:assembleMessagesDebug
> Task :app:prePhoneDebugBuild UP-TO-DATE
> Task :app:mergePhoneDebugNativeDebugMetadata NO-SOURCE
> Task :app:generatePhoneDebugResValues
> Task :app:generatePhoneDebugResources
> Task :app:packagePhoneDebugResources
> Task :app:processPhoneDebugNavigationResources
> Task :app:parsePhoneDebugLocalResources
> Task :app:generatePhoneDebugRFile
> Task :app:compilePhoneDebugKotlin NO-SOURCE
> Task :app:javaPreCompilePhoneDebug
> Task :app:compilePhoneDebugJavaWithJavac NO-SOURCE
> Task :app:generatePhoneDebugAssets UP-TO-DATE
> Task :app:mergePhoneDebugAssets
> Task :app:compressPhoneDebugAssets
> Task :app:generatePhoneDebugGlobalSynthetics
> Task :app:checkPhoneDebugDuplicateClasses
> Task :app:desugarPhoneDebugFileDependencies
> Task :app:mergeExtDexPhoneDebug
> Task :app:mergeLibDexPhoneDebug
> Task :app:compressPhoneDebugJavaRes NO-SOURCE
> Task :app:mergePhoneDebugJavaResource
> Task :app:checkPhoneDebugAarMetadata
> Task :app:mapPhoneDebugSourceSetPaths
> Task :app:compilePhoneDebugNavigationResources
> Task :app:mergePhoneDebugResources
> Task :app:createPhoneDebugCompatibleScreenManifests
> Task :app:extractDeepLinksPhoneDebug

> Task :app:processPhoneDebugMainManifest
/home/runner/work/plenty-talk/plenty-talk/android/app/src/main/AndroidManifest.xml:38:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processPhoneDebugManifest
> Task :app:processPhoneDebugManifestForPackage
> Task :app:processPhoneDebugResources
> Task :app:dexBuilderPhoneDebug
> Task :app:mergeProjectDexPhoneDebug
> Task :app:mergePhoneDebugJniLibFolders
> Task :app:mergePhoneDebugNativeLibs

> Task :app:stripPhoneDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libc++_shared.so, libplenty_talk.so. Run with --info option to learn more.

> Task :app:validateSigningPhoneDebug
> Task :app:writePhoneDebugAppMetadata
> Task :app:writePhoneDebugSigningConfigVersions

> Task :app:packagePhoneDebug FAILED
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797493105025.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:packagePhoneDebug' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing com.android.build.gradle.tasks.PackageAndroidArtifact$IncrementalSplitterRunnable

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 1m 13s
121 actionable tasks: 121 executed
```
