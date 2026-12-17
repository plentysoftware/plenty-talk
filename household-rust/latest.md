# household-rust: failure

- commit: f17a4e9c94da82162393ce52497d1e6a0af77198
- ref: rust
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/49998224607
- time: 2026-12-17T07:18:52Z

## Errors
```
FAILURE: Build completed with 2 failures.

1: Task failed with an exception.
-----------
* What went wrong:
Execution failed for task ':app:generateMessagesDebugGlobalSynthetics' (registered by plugin 'com.android.internal.application').
> Java heap space

* Try:
> Run with --stacktrace option to get the stack trace.
--
* What went wrong:
Execution failed for task ':app:packageContactsDebug' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing com.android.build.gradle.tasks.PackageAndroidArtifact$IncrementalSplitterRunnable

* Try:
> Run with --stacktrace option to get the stack trace.
```
## End of the log
```
Note: Some input files use or override a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :app:compressContactsDebugAssets
> Task :shell:bundleLibCompileToJarDebug
> Task :app:generateContactsDebugGlobalSynthetics
> Task :app:compileContactsDebugKotlin NO-SOURCE
> Task :app:compileContactsDebugJavaWithJavac NO-SOURCE
> Task :app:compressContactsDebugJavaRes NO-SOURCE
> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :app:mergeContactsDebugJavaResource
> Task :app:desugarContactsDebugFileDependencies
> Task :app:checkContactsDebugDuplicateClasses
> Task :shell:bundleLibRuntimeToDirDebug
> Task :app:mapContactsDebugSourceSetPaths
> Task :shell:writeDebugAarMetadata
> Task :app:compileContactsDebugNavigationResources
> Task :app:checkContactsDebugAarMetadata
> Task :app:createContactsDebugCompatibleScreenManifests
> Task :app:extractDeepLinksContactsDebug
> Task :shell:extractDeepLinksDebug

> Task :shell:processDebugManifest
/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:95:9-96:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:95 to replace other declarations but no other declaration present

> Task :app:mergeContactsDebugResources

> Task :app:processContactsDebugMainManifest
/home/runner/work/plenty-talk/plenty-talk/android/app/src/main/AndroidManifest.xml:38:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processContactsDebugManifest
> Task :shell:mapDebugSourceSetPaths
> Task :app:processContactsDebugManifestForPackage
> Task :shell:compileDebugLibraryResources
> Task :app:mergeLibDexContactsDebug
> Task :app:mergeContactsDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:processContactsDebugResources
> Task :app:mergeExtDexContactsDebug
> Task :app:validateSigningContactsDebug
> Task :app:dexBuilderContactsDebug
> Task :app:mergeProjectDexContactsDebug
> Task :app:writeContactsDebugAppMetadata
> Task :app:writeContactsDebugSigningConfigVersions
> Task :app:preMessagesDebugBuild UP-TO-DATE
> Task :app:mergeMessagesDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateMessagesDebugResValues
> Task :app:generateMessagesDebugResources
> Task :app:packageMessagesDebugResources
> Task :app:mergeContactsDebugNativeLibs
> Task :app:processMessagesDebugNavigationResources
> Task :app:javaPreCompileMessagesDebug
> Task :app:generateMessagesDebugAssets UP-TO-DATE
> Task :app:mergeMessagesDebugAssets
> Task :app:compressMessagesDebugAssets
> Task :app:parseMessagesDebugLocalResources

> Task :app:stripContactsDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libc++_shared.so, libplenty_talk.so. Run with --info option to learn more.

> Task :app:generateMessagesDebugRFile
> Task :app:compileMessagesDebugKotlin NO-SOURCE
> Task :app:compileMessagesDebugJavaWithJavac NO-SOURCE

> Task :app:packageContactsDebug
There are no .so files available to package in the APK for arm64-v8a.
There are no .so files available to package in the APK for armeabi-v7a.

Exception in thread "ForkJoinPool-4-worker-2" java.lang.OutOfMemoryError: Java heap space
Exception in thread "ForkJoinPool-4-worker-1" java.lang.OutOfMemoryError: Java heap space
Exception in thread "WorkerExecutor Queue" java.lang.OutOfMemoryError: Java heap space
Exception in thread "ForkJoinPool-4-worker-4" java.lang.OutOfMemoryError: Java heap space

> Task :app:generateMessagesDebugGlobalSynthetics FAILED
> Task :app:packageContactsDebug FAILED
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797491699607.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/android/build/reports/problems/problems-report.html

FAILURE: Build completed with 2 failures.

1: Task failed with an exception.
-----------
* What went wrong:
Execution failed for task ':app:generateMessagesDebugGlobalSynthetics' (registered by plugin 'com.android.internal.application').
> Java heap space

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.
==============================================================================

2: Task failed with an exception.
-----------
* What went wrong:
Execution failed for task ':app:packageContactsDebug' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing com.android.build.gradle.tasks.PackageAndroidArtifact$IncrementalSplitterRunnable

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.
==============================================================================

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 1m 10s
61 actionable tasks: 61 executed
```
