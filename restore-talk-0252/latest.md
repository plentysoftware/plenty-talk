# restore-talk-0252: failure

- commit: 3b62a56f6a3b99583379cdd61ca1bc018acc9ef0
- ref: talk-0252
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52521122763
- pictures: in the run's downloads (14 days)
- time: 2026-12-29T12:34:30Z

## Errors
```
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
   Compiling turboshake v0.7.1
   Compiling strum v0.28.0
   Compiling p384 v0.14.0
   Compiling p521 v0.14.1
   Compiling vtable-macro v0.5.2 (/home/runner/work/plenty-talk/slint/helper_crates/vtable/macro)
   Compiling proc-macro-error-attr3 v3.2.0
   Compiling i-slint-compiler v1.20.0 (/home/runner/work/plenty-talk/slint/internal/compiler)
   Compiling proc-macro-error3 v3.2.0
   Compiling vtable v0.5.2 (/home/runner/work/plenty-talk/slint/helper_crates/vtable)
   Compiling android-activity v0.6.2
   Compiling ureq v3.6.1
   Compiling i18n-embed v0.16.0
   Compiling hpke v0.15.3
   Compiling cookie-factory v0.3.3
   Compiling parley v0.13.0
   Compiling rand v0.10.5
   Compiling salsa20 v0.11.0
   Compiling pbkdf2 v0.13.0
   Compiling secrecy v0.10.3
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core-macros)
   Compiling plenty-protocol v0.35.0 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-protocol)
   Compiling age-core v0.13.0
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core)
   Compiling plenty-sync v0.35.0 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-sync)
   Compiling pdf-writer v0.16.0
   Compiling zip v9.10.1
   Compiling symphonia-format-riff v0.6.1
   Compiling i18n-embed-fl v0.10.1
   Compiling glutin v0.32.3
   Compiling scrypt v0.12.0
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-talk/slint/internal/renderers/skia)
   Compiling skia-safe v0.157.0
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling symphonia-bundle-mp3 v0.6.1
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
   Compiling plenty-pdf v0.35.0 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-pdf)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/android-activity)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling plenty-photo v0.35.0 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-photo)
   Compiling plenty-ui v0.35.0 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling plenty-privacy v0.35.0 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
   Compiling plenty-audio v0.35.0 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-store v0.35.0 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-backup v0.35.0 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/build)
   Compiling plenty-shell v0.35.0 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling plenty-talk v0.25.1 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/macros)
   Compiling talk v0.25.1 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
warning: plenty-talk@0.25.1: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.1:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:374:25
warning: plenty-talk@0.25.1:     |
warning: plenty-talk@0.25.1: 374 |                         viewport-width: max(self.width, chips.preferred-width);
warning: plenty-talk@0.25.1:     |                         ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.1:     |
warning: plenty-talk@0.25.1: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.1:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:375:25
warning: plenty-talk@0.25.1:     |
warning: plenty-talk@0.25.1: 375 |                         viewport-height: self.height;
warning: plenty-talk@0.25.1:     |                         ^^^^^^^^^^^^^^^
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
   Compiling whisper-rs v0.16.0
   Compiling plenty-transcribe v0.35.0 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling talk-logic v0.25.1 (/home/runner/work/plenty-talk/plenty-talk/crates/logic)
error[E0599]: no method named `invoke_take_back_focus` found for reference `&slint_generatedTalkWindow::TalkWindow` in the current scope
      --> src/news.rs:60:9
       |
    60 |     win.invoke_take_back_focus();
       |         ^^^^^^^^^^^^^^^^^^^^^^
       |
help: there is a method `invoke_call_back` with a similar name, but with different arguments
      --> /home/runner/work/plenty-talk/plenty-talk/crates/app/target/x86_64-linux-android/release/build/plenty-talk/66930d05441c4f88/out/app.rs:276148:10
       |
275722 |      impl r#TalkWindow {
...
276148 |          pub fn invoke_call_back (& self , arg_0 : i32 ,) -> () {
       |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

For more information about this error, try `rustc --explain E0599`.
warning: plenty-talk@0.25.1: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.1:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:374:25
warning: plenty-talk@0.25.1:     |
warning: plenty-talk@0.25.1: 374 |                         viewport-width: max(self.width, chips.preferred-width);
warning: plenty-talk@0.25.1:     |                         ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.1:     |
warning: plenty-talk@0.25.1: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.1:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:375:25
warning: plenty-talk@0.25.1:     |
warning: plenty-talk@0.25.1: 375 |                         viewport-height: self.height;
warning: plenty-talk@0.25.1:     |                         ^^^^^^^^^^^^^^^
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
