# restore-talk-0250: failure

- commit: d61b2071ee1ababbddc72c13eb21120bc8bf10e6
- ref: talk-0250
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52091812974
- pictures: in the run's downloads (14 days)
- time: 2026-12-27T10:03:29Z

## Errors
```
error: could not compile `plenty-talk` (lib) due to 3 previous errors
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
   Compiling cookie-factory v0.3.3
   Compiling parley v0.13.0
   Compiling rand v0.10.5
   Compiling salsa20 v0.11.0
   Compiling pbkdf2 v0.13.0
   Compiling secrecy v0.10.3
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core-macros)
   Compiling proc-macro-error3 v3.2.0
   Compiling age-core v0.13.0
   Compiling i18n-embed-fl v0.10.1
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core)
   Compiling scrypt v0.12.0
   Compiling skia-safe v0.157.0
   Compiling plenty-sync v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-sync)
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling symphonia-format-riff v0.6.1
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling aes v0.9.4
   Compiling ecb v0.2.1
   Compiling cbc v0.2.1
   Compiling md-5 v0.11.0
   Compiling zip v9.10.1
   Compiling lopdf v0.48.0
   Compiling symphonia v0.6.1
   Compiling age v0.13.0
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/vendor/accesskit_android-0.9.1)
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
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling plenty-privacy v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
   Compiling plenty-audio v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-ui v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling plenty-backup v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/build)
   Compiling plenty-store v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-talk v0.25.0 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling plenty-shell v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/macros)
   Compiling talk v0.25.0 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
   Compiling whisper-rs v0.16.0
   Compiling plenty-transcribe v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling talk-logic v0.25.0 (/home/runner/work/plenty-talk/plenty-talk/crates/logic)
error[E0308]: mismatched types
   --> src/android.rs:716:54
    |
716 |         let _ = plenty_shell::notify::cancel(self.0, &not_sent_note(to));
    |                 ----------------------------         ^^^^^^^^^^^^^^^^^^ expected `i32`, found `&i32`
    |                 |
    |                 arguments to this function are incorrect
    |
note: function defined here
   --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell/src/notify.rs:525:8
    |
525 | pub fn cancel(phone: &Phone, id: i32) -> Result<(), String> {
    |        ^^^^^^
help: consider removing the borrow
    |
716 -         let _ = plenty_shell::notify::cancel(self.0, &not_sent_note(to));
716 +         let _ = plenty_shell::notify::cancel(self.0, not_sent_note(to));
    |

error[E0308]: mismatched types
   --> src/android.rs:964:61
    |
964 |                     let _ = plenty_shell::notify::cancel(p, &not_sent_note(&to));
    |                             ----------------------------    ^^^^^^^^^^^^^^^^^^^ expected `i32`, found `&i32`
    |                             |
    |                             arguments to this function are incorrect
    |
note: function defined here
   --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell/src/notify.rs:525:8
    |
525 | pub fn cancel(phone: &Phone, id: i32) -> Result<(), String> {
    |        ^^^^^^
help: consider removing the borrow
    |
964 -                     let _ = plenty_shell::notify::cancel(p, &not_sent_note(&to));
964 +                     let _ = plenty_shell::notify::cancel(p, not_sent_note(&to));
    |

error[E0308]: mismatched types
   --> src/android.rs:984:65
    |
984 |                         let _ = plenty_shell::notify::cancel(p, &not_sent_note(&to));
    |                                 ----------------------------    ^^^^^^^^^^^^^^^^^^^ expected `i32`, found `&i32`
    |                                 |
    |                                 arguments to this function are incorrect
    |
note: function defined here
   --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell/src/notify.rs:525:8
    |
525 | pub fn cancel(phone: &Phone, id: i32) -> Result<(), String> {
    |        ^^^^^^
help: consider removing the borrow
    |
984 -                         let _ = plenty_shell::notify::cancel(p, &not_sent_note(&to));
984 +                         let _ = plenty_shell::notify::cancel(p, not_sent_note(&to));
    |

For more information about this error, try `rustc --explain E0308`.
error: could not compile `plenty-talk` (lib) due to 3 previous errors
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
