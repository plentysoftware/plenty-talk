# restore-talk-0256: cancelled

- commit: cc2a9f6af88c184fd828134d17b46f06c5eab246
- ref: talk-0256
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52901415433
- pictures: in the run's downloads (14 days)
- time: 2026-12-31T04:31:03Z

## Errors
```
```
## End of the log
```
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
     Locking 751 packages to highest compatible versions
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
   Compiling plenty-model v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-model)
   Compiling plenty-crypto v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-crypto)
   Compiling plenty-protocol v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-protocol)
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core)
   Compiling plenty-sync v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-sync)
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-talk/slint/internal/renderers/skia)
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-pdf)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/android-activity)
   Compiling plenty-photo v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-photo)
   Compiling plenty-ui v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling plenty-privacy v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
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
   Compiling plenty-audio v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-store v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-backup v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling plenty-talk v0.25.6 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling plenty-transcribe v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling plenty-shell v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling talk v0.25.6 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
   Compiling plenty-ocr v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ocr)
   Compiling talk-logic v0.25.6 (/home/runner/work/plenty-talk/plenty-talk/crates/logic)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
warning: plenty-talk@0.25.6: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.6:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:326:13
warning: plenty-talk@0.25.6:     |
warning: plenty-talk@0.25.6: 326 |             viewport-width: self.visible-width;
warning: plenty-talk@0.25.6:     |             ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.6:     |
warning: plenty-talk@0.25.6: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.6:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:327:13
warning: plenty-talk@0.25.6:     |
warning: plenty-talk@0.25.6: 327 |             viewport-height: root.whole-scrolls ? max(self.visible-height, box.preferred-height) : self.visible-height;
warning: plenty-talk@0.25.6:     |             ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.6: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.6:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:330:31
warning: plenty-talk@0.25.6:     |
warning: plenty-talk@0.25.6: 330 |                 height: whole.viewport-height;
warning: plenty-talk@0.25.6:     |                               ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.6: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.6:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:329:30
warning: plenty-talk@0.25.6:     |
warning: plenty-talk@0.25.6: 329 |                 width: whole.viewport-width;
warning: plenty-talk@0.25.6:     |                              ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.6: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.6:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:374:25
warning: plenty-talk@0.25.6:     |
warning: plenty-talk@0.25.6: 374 |                         viewport-width: max(self.width, chips.preferred-width);
warning: plenty-talk@0.25.6:     |                         ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.6: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.6:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:375:25
warning: plenty-talk@0.25.6:     |
warning: plenty-talk@0.25.6: 375 |                         viewport-height: self.height;
warning: plenty-talk@0.25.6:     |                         ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.6: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.6:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/viewfinder.slint:121:17
warning: plenty-talk@0.25.6:     |
warning: plenty-talk@0.25.6: 121 |                 viewport-width: max(self.width, found-chips.preferred-width);
warning: plenty-talk@0.25.6:     |                 ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.6: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.6:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/viewfinder.slint:122:17
warning: plenty-talk@0.25.6:     |
warning: plenty-talk@0.25.6: 122 |                 viewport-height: self.height;
warning: plenty-talk@0.25.6:     |                 ^^^^^^^^^^^^^^^
```
