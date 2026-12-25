# restore-talk-0247b: cancelled

- commit: cb5f5d9476d998c9de37709702a4caf3ef197104
- ref: talk-0247b
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51731522387
- time: 2026-12-25T05:27:10Z

## Errors
```
```
## End of the log
```
warning: Environment variable `ANDROID_NDK_HOME = "/usr/local/lib/android/sdk/ndk/30.0.16248370"` doesn't match `ANDROID_NDK_ROOT = "/usr/local/lib/android/sdk/ndk/27.3.13750724"`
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
   Compiling plenty-model v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-model)
   Compiling plenty-crypto v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-crypto)
   Compiling plenty-protocol v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-protocol)
   Compiling plenty-sync v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-sync)
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core)
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-talk/slint/internal/renderers/skia)
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-pdf)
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
   Compiling plenty-photo v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-photo)
   Compiling plenty-privacy v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-ui v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling plenty-audio v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-store v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-backup v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling plenty-talk v0.24.7 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling plenty-shell v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling plenty-transcribe v0.34.6 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling talk v0.24.7 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
   Compiling talk-logic v0.24.7 (/home/runner/work/plenty-talk/plenty-talk/crates/logic)
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
```
