# screens-rust: failure

- commit: 0a7525955bd496bafd1487cd096e2bdedb429379
- ref: rust
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/49999715073
- time: 2026-12-17T07:26:16Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:packageMessagesDebug' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing com.android.build.gradle.tasks.PackageAndroidArtifact$IncrementalSplitterRunnable

* Try:
> Run with --stacktrace option to get the stack trace.
```
## End of the log
```
> Task :app:mergeLibDexContactsDebug
> Task :shell:writeDebugAarMetadata
> Task :app:checkContactsDebugAarMetadata
> Task :app:mapContactsDebugSourceSetPaths
> Task :app:compileContactsDebugNavigationResources
> Task :app:mergeContactsDebugResources
> Task :app:createContactsDebugCompatibleScreenManifests
> Task :app:extractDeepLinksContactsDebug
> Task :shell:extractDeepLinksDebug

> Task :shell:processDebugManifest
/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:95:9-96:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:95 to replace other declarations but no other declaration present

> Task :app:processContactsDebugMainManifest
/home/runner/work/plenty-talk/plenty-talk/android/app/src/main/AndroidManifest.xml:38:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processContactsDebugManifest
> Task :app:processContactsDebugManifestForPackage
> Task :shell:mapDebugSourceSetPaths
> Task :shell:compileDebugLibraryResources
> Task :app:processContactsDebugResources
> Task :app:dexBuilderContactsDebug
> Task :app:mergeProjectDexContactsDebug
> Task :app:mergeContactsDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:mergeContactsDebugNativeLibs

> Task :app:stripContactsDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libc++_shared.so, libplenty_talk.so. Run with --info option to learn more.

> Task :app:validateSigningContactsDebug
> Task :app:writeContactsDebugAppMetadata
> Task :app:writeContactsDebugSigningConfigVersions

> Task :app:packageContactsDebug
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createContactsDebugApkListingFileRedirect
> Task :app:assembleContactsDebug
> Task :app:preMessagesDebugBuild UP-TO-DATE
> Task :app:mergeMessagesDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateMessagesDebugResValues
> Task :app:generateMessagesDebugResources
> Task :app:packageMessagesDebugResources
> Task :app:processMessagesDebugNavigationResources
> Task :app:parseMessagesDebugLocalResources
> Task :app:generateMessagesDebugRFile
> Task :app:compileMessagesDebugKotlin NO-SOURCE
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

> Task :app:packageMessagesDebug FAILED
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797492145881.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:packageMessagesDebug' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing com.android.build.gradle.tasks.PackageAndroidArtifact$IncrementalSplitterRunnable

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 1m 10s
86 actionable tasks: 86 executed
```
