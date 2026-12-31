# restore-talk-0257: cancelled

- commit: 0faf35a46960f37f419b3c44d72d809cad7830ca
- ref: talk-0257
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/53018278531
- pictures: in the run's downloads (14 days)
- time: 2026-12-31T18:46:22Z

## Errors
```
```
## End of the log
```
   Compiling hpke v0.15.3
   Compiling cookie-factory v0.3.3
   Compiling parley v0.13.0
   Compiling rand v0.10.5
   Compiling salsa20 v0.11.0
   Compiling pbkdf2 v0.13.0
   Compiling secrecy v0.10.3
   Compiling plenty-protocol v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-protocol)
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core-macros)
   Compiling rten-simd v0.28.0
   Compiling pdf-writer v0.16.0
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core)
   Compiling symphonia-format-riff v0.6.1
   Compiling i18n-embed-fl v0.10.1
   Compiling age-core v0.13.0
   Compiling zip v9.10.1
   Compiling glutin v0.32.3
   Compiling plenty-sync v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-sync)
   Compiling scrypt v0.12.0
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-talk/slint/internal/renderers/skia)
   Compiling skia-safe v0.157.0
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling accesskit_consumer v0.39.3
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling ecb v0.2.1
   Compiling cbc v0.2.1
   Compiling aes v0.9.4
   Compiling md-5 v0.11.0
   Compiling lopdf v0.48.0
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
   Compiling symphonia v0.6.1
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling whisper-rs v0.16.0
   Compiling age v0.13.0
   Compiling plenty-pdf v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-pdf)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/android-activity)
   Compiling rten-gemm v0.28.0
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling rten-vecmath v0.28.0
   Compiling rten-shape-inference v0.28.0
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling num_cpus v1.17.0
   Compiling rten-onnx v0.28.0
   Compiling plenty-photo v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-photo)
   Compiling plenty-ui v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling rten v0.28.0
   Compiling plenty-privacy v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
   Compiling plenty-audio v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-backup v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/build)
   Compiling rten-imageproc v0.28.0
   Compiling rten-sequence v0.28.0
   Compiling plenty-talk v0.25.6 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling plenty-transcribe v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/macros)
   Compiling talk v0.25.6 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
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
   Compiling ocrs v0.14.0
   Compiling plenty-ocr v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ocr)
   Compiling rusqlite v0.43.0
   Compiling plenty-store v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-shell v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling talk-logic v0.25.6 (/home/runner/work/plenty-talk/plenty-talk/crates/logic)
```
