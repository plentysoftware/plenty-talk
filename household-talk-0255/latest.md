# household-talk-0255: failure

- commit: 947921a2c335ba9de0660d033512d4f7cba8f1fa
- ref: talk-0255
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52820820878
- time: 2026-12-30T19:37:59Z

## Errors
```
error: failed to run custom build command for `plenty-talk v0.25.4 (/home/runner/work/plenty-talk/plenty-talk/crates/app)`

Caused by:
  process didn't exit successfully: `/home/runner/work/plenty-talk/plenty-talk/crates/app/target/release/build/plenty-talk/165c0ea56224c3c7/out/build_script_build` (exit status: 1)
  --- stderr
--
  error: Duplicated callback declaration
      --> /home/runner/work/plenty-talk/plenty-talk/crates/app/ui/app.slint:216:14
       |
   216 |     callback chip-chosen(string);
       |              ^^^^^^^^^^^
  error: Cannot convert string to int
      --> /home/runner/work/plenty-talk/plenty-talk/crates/app/ui/app.slint:1075:54
       |
  1075 |                     chosen(id) => { root.chip-chosen(id); }
       |                                                      ^^
```
## End of the log
```
=== the build
warning: Environment variable `ANDROID_NDK_HOME = "/usr/local/lib/android/sdk/ndk/30.0.16248370"` doesn't match `ANDROID_NDK_ROOT = "/usr/local/lib/android/sdk/ndk/27.3.13750724"`
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
     Locking 731 packages to highest compatible versions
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
   Compiling plenty-model v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-model)
   Compiling plenty-crypto v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-crypto)
   Compiling plenty-protocol v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-protocol)
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core)
   Compiling plenty-sync v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-sync)
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-talk/slint/internal/renderers/skia)
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/vendor/accesskit_android-0.9.1)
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
   Compiling plenty-pdf v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-pdf)
   Compiling plenty-photo v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-photo)
   Compiling plenty-ui v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-privacy v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
   Compiling plenty-audio v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-store v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-backup v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling plenty-talk v0.25.4 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling plenty-shell v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling plenty-transcribe v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling talk v0.25.4 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
error: failed to run custom build command for `plenty-talk v0.25.4 (/home/runner/work/plenty-talk/plenty-talk/crates/app)`

Caused by:
  process didn't exit successfully: `/home/runner/work/plenty-talk/plenty-talk/crates/app/target/release/build/plenty-talk/165c0ea56224c3c7/out/build_script_build` (exit status: 1)
  --- stderr
  warning: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:326:13
       |
   326 |             viewport-width: self.visible-width;
       |             ^^^^^^^^^^^^^^
       |
  warning: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:327:13
       |
   327 |             viewport-height: root.whole-scrolls ? max(self.visible-height, box.preferred-height) : self.visible-height;
       |             ^^^^^^^^^^^^^^^
  warning: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:330:31
       |
   330 |                 height: whole.viewport-height;
       |                               ^^^^^^^^^^^^^^^
  warning: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:329:30
       |
   329 |                 width: whole.viewport-width;
       |                              ^^^^^^^^^^^^^^
  warning: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:374:25
       |
   374 |                         viewport-width: max(self.width, chips.preferred-width);
       |                         ^^^^^^^^^^^^^^
  warning: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
      --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:375:25
       |
   375 |                         viewport-height: self.height;
       |                         ^^^^^^^^^^^^^^^
  error: Duplicated callback declaration
      --> /home/runner/work/plenty-talk/plenty-talk/crates/app/ui/app.slint:216:14
       |
   216 |     callback chip-chosen(string);
       |              ^^^^^^^^^^^
  error: Cannot convert string to int
      --> /home/runner/work/plenty-talk/plenty-talk/crates/app/ui/app.slint:1075:54
       |
  1075 |                     chosen(id) => { root.chip-chosen(id); }
       |                                                      ^^
  ["/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:326: The property 'viewport-width' has been deprecated: Please use 'content-width' instead", "/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:327: The property 'viewport-height' has been deprecated: Please use 'content-height' instead", "/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:330: The property 'viewport-height' has been deprecated: Please use 'content-height' instead", "/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:329: The property 'viewport-width' has been deprecated: Please use 'content-width' instead", "/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:374: The property 'viewport-width' has been deprecated: Please use 'content-width' instead", "/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:375: The property 'viewport-height' has been deprecated: Please use 'content-height' instead", "/home/runner/work/plenty-talk/plenty-talk/crates/app/ui/app.slint:216: Duplicated callback declaration", "/home/runner/work/plenty-talk/plenty-talk/crates/app/ui/app.slint:1075: Cannot convert string to int"]
warning: build failed, waiting for other jobs to finish...
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
