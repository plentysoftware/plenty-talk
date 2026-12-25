# restore-talk-0249: failure

- commit: a6f605341a5776514bc930489d0b6fd8f4c322f7
- ref: talk-0249
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51839429965
- pictures: in the run's downloads (14 days)
- time: 2026-12-25T19:55:37Z

## Errors
```
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
     Locking 729 packages to highest compatible versions
      Adding generic-array v0.14.7 (available: v0.14.9)
      Adding icu_collections v2.3.0 (available: v2.4.0)
      Adding icu_decimal v2.3.0 (available: v2.4.0)
      Adding icu_decimal_data v2.3.0 (available: v2.4.0)
      Adding icu_locale_fallback v2.3.0 (available: v2.4.0)
      Adding icu_locale_fallback_data v2.3.0 (available: v2.4.0)
      Adding icu_normalizer v2.3.0 (available: v2.4.0)
      Adding icu_normalizer_data v2.3.0 (available: v2.4.0)
      Adding icu_plurals v2.3.0 (available: v2.4.0)
      Adding icu_plurals_data v2.3.0 (available: v2.4.0)
      Adding icu_properties v2.3.0 (available: v2.4.0)
      Adding icu_properties_data v2.3.0 (available: v2.4.0)
      Adding icu_segmenter v2.3.0 (available: v2.4.0)
      Adding icu_segmenter_data v2.3.0 (available: v2.4.0)
   Compiling plenty-model v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-model)
   Compiling plenty-crypto v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-crypto)
   Compiling plenty-protocol v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-protocol)
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core)
   Compiling plenty-sync v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-sync)
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-talk/slint/internal/renderers/skia)
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-pdf)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/android-activity)
warning: unused `std::result::Result` that must be used
   --> /home/runner/work/plenty-talk/slint/internal/renderers/skia/opengl_surface.rs:702:9
    |
702 |         gr_context.flush_and_submit();
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: this `Result` may be an `Err` variant, which should be handled
    = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: if you wish to disregard this recommendation, use `let _ = ...` to ignore the value
    |
702 |         let _ = gr_context.flush_and_submit();
    |         +++++++

warning: `i-slint-renderer-skia` (lib) generated 1 warning
   Compiling plenty-photo v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-photo)
   Compiling plenty-ui v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling plenty-privacy v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
   Compiling plenty-audio v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-store v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-backup v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling plenty-shell v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling plenty-talk v0.24.9 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling plenty-transcribe v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling talk v0.24.9 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
   Compiling talk-logic v0.24.9 (/home/runner/work/plenty-talk/plenty-talk/crates/logic)
error[E0618]: expected function, found `&[u8]`
    --> src/lib.rs:4407:30
     |
1592 | fn logo(f: Flavour) -> &'static [u8] {
     | ------------------------------------ this function of the same name is available here, but it's shadowed by the local binding
...
4225 |     let logo: &[u8] = match f {
     |         ---- `logo` has type `&[u8]`
...
4407 |             set_qr_logo(win, logo(s.f), s.f.name());
     |                              ^^^^-----
     |                              |
     |                              call expression requires function

For more information about this error, try `rustc --explain E0618`.
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
