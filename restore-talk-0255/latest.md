# restore-talk-0255: failure

- commit: 947921a2c335ba9de0660d033512d4f7cba8f1fa
- ref: talk-0255
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52820750670
- pictures: in the run's downloads (14 days)
- time: 2026-12-30T19:14:18Z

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
   Compiling hpke v0.15.3
   Compiling i-slint-compiler v1.20.0 (/home/runner/work/plenty-talk/slint/internal/compiler)
   Compiling proc-macro-error3 v3.2.0
   Compiling ureq v3.6.1
   Compiling android-activity v0.6.2
   Compiling vtable v0.5.2 (/home/runner/work/plenty-talk/slint/helper_crates/vtable)
   Compiling i18n-embed v0.16.0
   Compiling cookie-factory v0.3.3
   Compiling parley v0.13.0
   Compiling rand v0.10.5
   Compiling salsa20 v0.11.0
   Compiling pbkdf2 v0.13.0
   Compiling secrecy v0.10.3
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core-macros)
   Compiling plenty-protocol v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-protocol)
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core)
   Compiling pdf-writer v0.16.0
   Compiling symphonia-format-riff v0.6.1
   Compiling i18n-embed-fl v0.10.1
   Compiling age-core v0.13.0
   Compiling zip v9.10.1
   Compiling glutin v0.32.3
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-talk/slint/internal/renderers/skia)
   Compiling plenty-sync v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-sync)
   Compiling scrypt v0.12.0
   Compiling skia-safe v0.157.0
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling aes v0.9.4
   Compiling ecb v0.2.1
   Compiling cbc v0.2.1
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
   Compiling rusqlite v0.41.1
   Compiling symphonia v0.6.1
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling age v0.13.0
   Compiling plenty-pdf v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-pdf)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/android-activity)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling plenty-photo v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-photo)
   Compiling plenty-ui v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling plenty-privacy v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
   Compiling plenty-audio v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-store v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-backup v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/build)
   Compiling plenty-shell v0.35.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling plenty-talk v0.25.4 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/macros)
   Compiling talk v0.25.4 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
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
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
