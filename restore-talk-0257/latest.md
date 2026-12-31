# restore-talk-0257: cancelled

- commit: d67f093a4c62b189f0a8e40d319ceac2ec99ff4d
- ref: talk-0257
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/53029142168
- pictures: in the run's downloads (14 days)
- time: 2026-12-31T20:00:45Z

## Errors
```
```
## End of the log
```
   Compiling fluent-syntax v0.12.0
   Compiling read-fonts v0.47.0
   Compiling image v0.25.10
   Compiling fluent-bundle v0.16.0
   Compiling parley_data v0.13.0
   Compiling skia-bindings v0.157.0
   Compiling idna v1.1.0
   Compiling futures-executor v0.3.34
   Compiling i18n-embed-impl v0.8.4
   Compiling skrifa v0.50.0
   Compiling symphonia-common v0.6.1
   Compiling icu_segmenter v2.3.0
   Compiling num_enum v0.7.7
   Compiling plenty-crypto v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-crypto)
   Compiling const-field-offset-macro v0.2.1 (/home/runner/work/plenty-talk/slint/helper_crates/const-field-offset/macro)
   Compiling jni-macros v0.22.5
   Compiling const-field-offset v0.2.1 (/home/runner/work/plenty-talk/slint/helper_crates/const-field-offset)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling parley_engine v0.13.0
   Compiling ndk v0.9.0
   Compiling swash v0.2.11
   Compiling futures v0.3.34
   Compiling url v2.5.9
   Compiling fluent v0.17.0
   Compiling jni v0.22.5
   Compiling lyon_extra v1.1.0
   Compiling vtable-macro v0.5.2 (/home/runner/work/plenty-talk/slint/helper_crates/vtable/macro)
   Compiling i-slint-compiler v1.20.0 (/home/runner/work/plenty-talk/slint/internal/compiler)
   Compiling i18n-embed v0.16.0
   Compiling android-activity v0.6.2
   Compiling vtable v0.5.2 (/home/runner/work/plenty-talk/slint/helper_crates/vtable)
   Compiling cookie-factory v0.3.3
   Compiling parley v0.13.0
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core-macros)
   Compiling proc-macro-error3 v3.2.0
   Compiling skia-safe v0.157.0
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core)
   Compiling i18n-embed-fl v0.10.1
   Compiling age-core v0.13.0
   Compiling plenty-sync v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-sync)
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling symphonia-format-riff v0.6.1
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling symphonia v0.6.1
   Compiling age v0.13.0
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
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
   Compiling lopdf v0.48.0
   Compiling plenty-audio v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-ui v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/build)
   Compiling plenty-store v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-privacy v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
   Compiling plenty-backup v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling plenty-talk v0.25.6 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling plenty-transcribe v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling plenty-shell v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/macros)
   Compiling talk v0.25.6 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
   Compiling ocrs v0.14.0
   Compiling talk-logic v0.25.6 (/home/runner/work/plenty-talk/plenty-talk/crates/logic)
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
   Compiling plenty-ocr v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ocr)
```
