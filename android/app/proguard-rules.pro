# plenty-shell's classes are called from Rust over JNI by name and named in the manifest (the in-call and screening
# services, the texting receivers, the roles request, the rows, the family's private contacts): never renamed or
# dropped. The manifest's own classes are all the shell's.
-keep class org.plentysoftware.shell.** { *; }
-keep class org.plentysoftware.talk.** { *; }
# zxing-android-embedded's ScanContract names androidx.activity's ActivityResultContract, which isn't in the app
# (Plenty Core's shell starts the scanner by intent, never through ScanContract); R8 stopped the release build on it.
-dontwarn androidx.activity.result.contract.ActivityResultContract
