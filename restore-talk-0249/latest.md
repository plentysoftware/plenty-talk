# restore-talk-0249: failure

- commit: 6cc86fe16034168803a5a753c25d995258b5f7dd
- ref: talk-0249
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51838829943
- pictures: in the run's downloads (14 days)
- time: 2026-12-25T19:49:43Z

## Errors
```
error: failed to run custom build command for `plenty-talk v0.24.9 (/home/runner/work/plenty-talk/plenty-talk/crates/app)`

Caused by:
  process didn't exit successfully: `/home/runner/work/plenty-talk/plenty-talk/crates/app/target/release/build/plenty-talk/32602e757ad6c0e1/out/build_script_build` (exit status: 1)
  --- stderr
  error: Cannot declare callback 'key' when a property with the same name exists
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:13:14
       |
    13 |     callback key(string);
       |              ^^^
--
  error: Cannot declare callback 'key' when a property with the same name exists
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:61:14
       |
    61 |     callback key(string);
       |              ^^^
  error: 'key' is not a callback in PinKeys
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:118:17
       |
   118 |                 key(k) => { root.key(k); }
       |                 ^^^
  error: 'key' is not a callback in PinKeys
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:174:13
       |
   174 |             key(k) => { root.key(k); }
       |             ^^^
  error: 'key' is not a callback in LockScreen
      --> /home/runner/work/plenty-talk/plenty-talk/crates/app/ui/app.slint:1392:9
       |
  1392 |         key(k) => { root.lock-key(k); }
       |         ^^^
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
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-pdf)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/android-activity)
   Compiling plenty-photo v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-photo)
   Compiling plenty-ui v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling plenty-privacy v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-audio v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-store v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-backup v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling plenty-talk v0.24.9 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling plenty-shell v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling plenty-transcribe v0.34.8 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling talk v0.24.9 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
error: failed to run custom build command for `plenty-talk v0.24.9 (/home/runner/work/plenty-talk/plenty-talk/crates/app)`

Caused by:
  process didn't exit successfully: `/home/runner/work/plenty-talk/plenty-talk/crates/app/target/release/build/plenty-talk/32602e757ad6c0e1/out/build_script_build` (exit status: 1)
  --- stderr
  error: Cannot declare callback 'key' when a property with the same name exists
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:13:14
       |
    13 |     callback key(string);
       |              ^^^
       |
  error: Cannot declare callback 'key' when a property with the same name exists
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:61:14
       |
    61 |     callback key(string);
       |              ^^^
  error: 'key' is not a callback in PinKeys
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:118:17
       |
   118 |                 key(k) => { root.key(k); }
       |                 ^^^
  error: 'key' is not a callback in PinKeys
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:174:13
       |
   174 |             key(k) => { root.key(k); }
       |             ^^^
  error: 'key' is not a callback in LockScreen
      --> /home/runner/work/plenty-talk/plenty-talk/crates/app/ui/app.slint:1392:9
       |
  1392 |         key(k) => { root.lock-key(k); }
       |         ^^^
  ["/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:13: Cannot declare callback 'key' when a property with the same name exists", "/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:61: Cannot declare callback 'key' when a property with the same name exists", "/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:118: 'key' is not a callback in PinKeys", "/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:174: 'key' is not a callback in PinKeys", "/home/runner/work/plenty-talk/plenty-talk/crates/app/ui/app.slint:1392: 'key' is not a callback in LockScreen"]
warning: build failed, waiting for other jobs to finish...
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
