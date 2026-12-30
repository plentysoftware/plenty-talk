# restore-talk-0255: failure

- commit: 85f671522a07bba1661042b1cac9c1173372c27f
- ref: talk-0255
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52827475215
- pictures: in the run's downloads (14 days)
- time: 2026-12-30T20:20:39Z

## Errors
```
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling aes v0.9.4
   Compiling ecb v0.2.1
   Compiling cbc v0.2.1
   Compiling md-5 v0.11.0
   Compiling whisper-rs v0.16.0
   Compiling rusqlite v0.41.1
   Compiling lopdf v0.48.0
   Compiling symphonia v0.6.1
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling age v0.13.0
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
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/android-activity)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling plenty-photo v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-photo)
   Compiling plenty-ui v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling plenty-privacy v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-audio v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-store v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-backup v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/build)
   Compiling plenty-talk v0.25.4 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling plenty-shell v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling plenty-transcribe v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/macros)
   Compiling talk v0.25.4 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
   Compiling talk-logic v0.25.4 (/home/runner/work/plenty-talk/plenty-talk/crates/logic)
warning: plenty-talk@0.25.4: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.4:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:326:13
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: 326 |             viewport-width: self.visible-width;
warning: plenty-talk@0.25.4:     |             ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.4:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:327:13
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: 327 |             viewport-height: root.whole-scrolls ? max(self.visible-height, box.preferred-height) : self.visible-height;
warning: plenty-talk@0.25.4:     |             ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.4: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.4:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:330:31
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: 330 |                 height: whole.viewport-height;
warning: plenty-talk@0.25.4:     |                               ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.4: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.4:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:329:30
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: 329 |                 width: whole.viewport-width;
warning: plenty-talk@0.25.4:     |                              ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.4: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.4:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:374:25
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: 374 |                         viewport-width: max(self.width, chips.preferred-width);
warning: plenty-talk@0.25.4:     |                         ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.4: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.4:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:375:25
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: 375 |                         viewport-height: self.height;
warning: plenty-talk@0.25.4:     |                         ^^^^^^^^^^^^^^^
error[E0616]: field `about` of struct `Listing` is private
   --> src/media.rs:183:29
    |
183 |     let about = u.more.list.about.clone();
    |                             ^^^^^ private field

For more information about this error, try `rustc --explain E0616`.
warning: plenty-talk@0.25.4: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.4:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:326:13
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: 326 |             viewport-width: self.visible-width;
warning: plenty-talk@0.25.4:     |             ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.4:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:327:13
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: 327 |             viewport-height: root.whole-scrolls ? max(self.visible-height, box.preferred-height) : self.visible-height;
warning: plenty-talk@0.25.4:     |             ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.4: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.4:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:330:31
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: 330 |                 height: whole.viewport-height;
warning: plenty-talk@0.25.4:     |                               ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.4: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.4:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:329:30
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: 329 |                 width: whole.viewport-width;
warning: plenty-talk@0.25.4:     |                              ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.4: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.4:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:374:25
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: 374 |                         viewport-width: max(self.width, chips.preferred-width);
warning: plenty-talk@0.25.4:     |                         ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.4: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.4:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:375:25
warning: plenty-talk@0.25.4:     |
warning: plenty-talk@0.25.4: 375 |                         viewport-height: self.height;
warning: plenty-talk@0.25.4:     |                         ^^^^^^^^^^^^^^^
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
