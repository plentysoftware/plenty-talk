# restore-talk-0251: failure

- commit: 7fc7960c78e19a84d4c496b08fccdce685451174
- ref: talk-0251
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52073466403
- pictures: in the run's downloads (14 days)
- time: 2026-12-27T07:14:43Z

## Errors
```
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
   Compiling futures-executor v0.3.34
   Compiling skia-bindings v0.157.0
   Compiling idna v1.1.0
   Compiling i18n-embed-impl v0.8.4
   Compiling x25519-dalek v3.0.0
   Compiling rustls-webpki v0.103.17
   Compiling symphonia-common v0.6.1
   Compiling icu_segmenter v2.3.0
   Compiling ndk-sys v0.6.0+11769913
   Compiling num_enum v0.7.6
   Compiling aead v0.6.1
   Compiling const-field-offset-macro v0.2.1 (/home/runner/work/plenty-talk/slint/helper_crates/const-field-offset/macro)
   Compiling jni-macros v0.22.5
   Compiling const-field-offset v0.2.1 (/home/runner/work/plenty-talk/slint/helper_crates/const-field-offset)
   Compiling chacha20poly1305 v0.11.0
   Compiling parley_engine v0.13.0
   Compiling ndk v0.9.0
   Compiling rustls v0.23.49
   Compiling x-wing v0.1.1
   Compiling swash v0.2.11
   Compiling url v2.5.9
   Compiling futures v0.3.34
   Compiling rspolib v0.1.2
   Compiling whisper-rs-sys v0.15.0
   Compiling jni v0.22.5
   Compiling fluent v0.17.0
   Compiling rust-embed v8.14.0
   Compiling webpki-roots v1.0.12
   Compiling jni v0.21.1
   Compiling turboshake v0.7.1
   Compiling strum v0.28.0
   Compiling plenty-crypto v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-crypto)
   Compiling p384 v0.14.0
   Compiling p521 v0.14.1
   Compiling rust-embed-utils v8.14.0
   Compiling lyon_extra v1.1.0
   Compiling vtable-macro v0.5.2 (/home/runner/work/plenty-talk/slint/helper_crates/vtable/macro)
   Compiling hpke v0.15.3
   Compiling i-slint-compiler v1.20.0 (/home/runner/work/plenty-talk/slint/internal/compiler)
   Compiling android-activity v0.6.2
   Compiling vtable v0.5.2 (/home/runner/work/plenty-talk/slint/helper_crates/vtable)
   Compiling ureq v3.6.1
   Compiling i18n-embed v0.16.0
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
   Compiling scrypt v0.12.0
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core)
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
error[E0502]: cannot borrow `u.k` as mutable because it is also borrowed as immutable
   --> src/lists.rs:340:13
    |
326 |     let names = |n: &str| u.name_for(n);
    |                 --------- - first borrow occurs due to use of `*u` in closure
    |                 |
    |                 immutable borrow occurs here
...
340 |             u.k.reread(talk_logic::wordings::FILE);
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
...
353 |                 &names,
    |                 ------ immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
