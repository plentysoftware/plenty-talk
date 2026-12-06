# household-p2-talk-release: failure

- commit: 8b7d85f949ced7355f19891f88b830331314df94
- ref: p2-talk
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/47632404685
- time: 2026-12-06T10:20:17Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:mergeFossTalkReleaseNativeLibs' (registered by plugin 'com.android.internal.application').
> Could not resolve all files for configuration ':app:fossTalkReleaseRuntimeClasspath'.
   > Failed to transform logger-1.0.3.jar (com.klinkerapps:logger:1.0.3) to match attributes {artifactType=android-jni, org.gradle.category=library, org.gradle.libraryelements=jar, org.gradle.status=release, org.gradle.usage=java-runtime}.
      > Could not download logger-1.0.3.jar (com.klinkerapps:logger:1.0.3)
         > Could not get resource 'https://repo.maven.apache.org/maven2/com/klinkerapps/logger/1.0.3/logger-1.0.3.jar'.
```
## End of the log
```
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1182:50 'static fun getBitmap(p0: ContentResolver!, p1: Uri!): Bitmap!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1342:62 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1342:65 'static field CONTENT_ITEM_TYPE: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1343:47 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1344:47 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1344:50 'static field PROTOCOL: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1345:47 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1345:50 'static field CUSTOM_PROTOCOL: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/Converters.kt:41:34 Condition is always 'false'.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/LocalContactsHelper.kt:21:97 Unchecked cast of 'MutableList<Contact?>' to 'ArrayList<Contact>'.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/LocalContactsHelper.kt:78:46 'static fun getBitmap(p0: ContentResolver!, p1: Uri!): Bitmap!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/LocalContactsHelper.kt:150:67 Unchecked cast of 'MutableList<Long?>' to 'ArrayList<Long>'.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/MyContextWrapper.kt:25:26 'constructor(p0: String!): Locale' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/MyContextWrapper.kt:38:71 'field locale: Locale!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/MyContextWrapper.kt:44:16 'field locale: Locale!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/SimpleContactsHelper.kt:333:38 'fun getDrawable(p0: Int): Drawable!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/SimpleContactsHelper.kt:385:22 'fun into(p0: Int, p1: Int): FutureTarget<Bitmap!>!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:141:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:141:28 'static field PROTOCOL_AIM: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:142:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:142:28 'static field PROTOCOL_YAHOO: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:143:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:143:28 'static field PROTOCOL_MSN: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:144:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:144:28 'static field PROTOCOL_ICQ: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:145:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:145:28 'static field PROTOCOL_SKYPE: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:146:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:146:28 'static field PROTOCOL_GOOGLE_TALK: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:147:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:147:28 'static field PROTOCOL_QQ: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:148:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:148:28 'static field PROTOCOL_JABBER: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:171:66 'static fun getBitmap(p0: ContentResolver!, p1: Uri!): Bitmap!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/interfaces/ItemMoveCallback.kt:23:40 'val adapterPosition: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/interfaces/ItemMoveCallback.kt:23:64 'val adapterPosition: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/models/SimpleContact.kt:68:38 'static fun compare(p0: String!, p1: String!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/models/SimpleContact.kt:88:38 'static fun compare(p0: String!, p1: String!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/models/contacts/Contact.kt:242:34 'static fun compare(p0: String!, p1: String!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/models/contacts/Contact.kt:261:38 'static fun compare(p0: String!, p1: String!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/FingerprintTab.kt:22:35 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/MyRecyclerView.kt:20:37 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/MyRecyclerView.kt:232:23 'val adapterPosition: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/RenamePatternTab.kt:135:24 Java type mismatch: inferred type is 'Date?', but 'Date' was expected.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuItemPopup.kt:124:35 'val defaultDisplay: Display!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuItemPopup.kt:124:50 'val width: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuView.kt:144:35 'val defaultDisplay: Display!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuView.kt:144:50 'val width: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/connect/ConnectJoinActivity.kt:253:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/connect/ConnectJoinActivity.kt:266:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/connect/FamilyContacts.kt:301:24 Unnecessary non-null assertion (!!) on a non-null receiver of type 'JsonObject'.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:54:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:55:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:56:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:57:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ConnectPage.kt:211:37 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsFile.kt:221:25 'when' expression over a subject of type 'Any?' is not exhaustive. Add a 'null' or 'else' branch.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsScreen.kt:483:30 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsScreen.kt:543:13 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/share/PlentyEverything.kt:590:26 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/share/PlentyTransferActivity.kt:333:52 Condition is always 'true'.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/sync/SyncCore.kt:284:33 Unnecessary non-null assertion (!!) on a non-null receiver of type 'Pair<String, FileRef>'.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/theme/PlentyRegion.kt:84:45 'constructor(p0: String!, p1: String!): Locale' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/ui/PlentyUi.kt:390:30 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:155:16 'var statusBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:156:16 'var navigationBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:344:20 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:366:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-talk/plenty-talk/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:426:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.

> Task :plenty-apps:commons:compileReleaseJavaWithJavac
> Task :plenty-apps:commons:mergeReleaseGeneratedProguardFiles
> Task :plenty-apps:commons:exportReleaseConsumerProguardFiles
> Task :plenty-apps:commons:compressReleaseJavaRes
> Task :plenty-apps:commons:bundleLibRuntimeToJarRelease
> Task :plenty-apps:commons:bundleLibCompileToJarRelease
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_2-1796552301213.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-talk/plenty-talk/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:mergeFossTalkReleaseNativeLibs' (registered by plugin 'com.android.internal.application').
> Could not resolve all files for configuration ':app:fossTalkReleaseRuntimeClasspath'.
   > Failed to transform logger-1.0.3.jar (com.klinkerapps:logger:1.0.3) to match attributes {artifactType=android-jni, org.gradle.category=library, org.gradle.libraryelements=jar, org.gradle.status=release, org.gradle.usage=java-runtime}.
      > Could not download logger-1.0.3.jar (com.klinkerapps:logger:1.0.3)
         > Could not get resource 'https://repo.maven.apache.org/maven2/com/klinkerapps/logger/1.0.3/logger-1.0.3.jar'.
            > Could not GET 'https://repo.maven.apache.org/maven2/com/klinkerapps/logger/1.0.3/logger-1.0.3.jar'.
               > Received status code 429 from server: Too Many Requests
   > Failed to transform okhttp-urlconnection-2.5.0.jar (com.squareup.okhttp:okhttp-urlconnection:2.5.0) to match attributes {artifactType=android-jni, org.gradle.category=library, org.gradle.libraryelements=jar, org.gradle.status=release, org.gradle.usage=java-runtime}.
      > Could not download okhttp-urlconnection-2.5.0.jar (com.squareup.okhttp:okhttp-urlconnection:2.5.0)
         > Could not get resource 'https://repo.maven.apache.org/maven2/com/squareup/okhttp/okhttp-urlconnection/2.5.0/okhttp-urlconnection-2.5.0.jar'.
            > Could not GET 'https://repo.maven.apache.org/maven2/com/squareup/okhttp/okhttp-urlconnection/2.5.0/okhttp-urlconnection-2.5.0.jar'.
               > Received status code 429 from server: Too Many Requests
   > Failed to transform okhttp-2.5.0.jar (com.squareup.okhttp:okhttp:2.5.0) to match attributes {artifactType=android-jni, org.gradle.category=library, org.gradle.libraryelements=jar, org.gradle.status=release, org.gradle.usage=java-runtime}.
      > Could not download okhttp-2.5.0.jar (com.squareup.okhttp:okhttp:2.5.0)
         > Could not get resource 'https://repo.maven.apache.org/maven2/com/squareup/okhttp/okhttp/2.5.0/okhttp-2.5.0.jar'.
            > Could not GET 'https://repo.maven.apache.org/maven2/com/squareup/okhttp/okhttp/2.5.0/okhttp-2.5.0.jar'.
               > Received status code 429 from server: Too Many Requests
   > Failed to transform okio-1.6.0.jar (com.squareup.okio:okio:1.6.0) to match attributes {artifactType=android-jni, org.gradle.category=library, org.gradle.libraryelements=jar, org.gradle.status=release, org.gradle.usage=java-runtime}.
      > Could not download okio-1.6.0.jar (com.squareup.okio:okio:1.6.0)
         > Could not get resource 'https://repo.maven.apache.org/maven2/com/squareup/okio/okio/1.6.0/okio-1.6.0.jar'.
            > Could not GET 'https://repo.maven.apache.org/maven2/com/squareup/okio/okio/1.6.0/okio-1.6.0.jar'.
               > Received status code 429 from server: Too Many Requests

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 1m 31s
40 actionable tasks: 40 executed
```
