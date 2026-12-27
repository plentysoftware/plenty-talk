# restore-talk-0250: failure

- commit: ee45423905406e38819bb8640caca7ab984414b5
- ref: talk-0250
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52089797098
- pictures: in the run's downloads (14 days)
- time: 2026-12-27T09:45:02Z

## Errors
```
error: failed to run custom build command for `plenty-talk v0.25.0 (/home/runner/work/plenty-talk/plenty-talk/crates/app)`

Caused by:
  process didn't exit successfully: `/home/runner/work/plenty-talk/plenty-talk/crates/app/target/release/build/plenty-talk/5b565c6b2280fb4f/out/build_script_build` (exit status: 1)
  --- stderr
  error: The `accessible-role` property must be a constant expression
     --> /home/runner/work/plenty-talk/plenty-talk/crates/app/ui/app.slint:942:42
      |
  942 |                         accessible-role: b.status-failed ? AccessibleRole.button : AccessibleRole.text;
      |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
## End of the log
```
   Compiling ml-kem v0.3.8
   Compiling bindgen v0.72.1
   Compiling poly1305 v0.9.1
   Compiling fluent-bundle v0.16.0
   Compiling snafu v0.8.9
   Compiling skrifa v0.50.0
   Compiling parley_data v0.13.0
   Compiling i18n-embed-impl v0.8.4
   Compiling skia-bindings v0.157.0
   Compiling futures-executor v0.3.34
   Compiling idna v1.1.0
   Compiling x25519-dalek v3.0.0
   Compiling rustls-webpki v0.103.17
   Compiling symphonia-common v0.6.1
   Compiling icu_segmenter v2.3.0
   Compiling ndk-sys v0.6.0+11769913
   Compiling num_enum v0.7.6
   Compiling aead v0.6.1
   Compiling jni-macros v0.22.5
   Compiling const-field-offset-macro v0.2.1 (/home/runner/work/plenty-talk/slint/helper_crates/const-field-offset/macro)
   Compiling const-field-offset v0.2.1 (/home/runner/work/plenty-talk/slint/helper_crates/const-field-offset)
   Compiling chacha20poly1305 v0.11.0
   Compiling ndk v0.9.0
   Compiling parley_engine v0.13.0
   Compiling rustls v0.23.49
   Compiling x-wing v0.1.1
   Compiling jni v0.22.5
   Compiling url v2.5.9
   Compiling futures v0.3.34
   Compiling swash v0.2.11
   Compiling whisper-rs-sys v0.15.0
   Compiling fluent v0.17.0
   Compiling rspolib v0.1.2
   Compiling rust-embed v8.14.0
   Compiling webpki-roots v1.0.12
   Compiling jni v0.21.1
   Compiling turboshake v0.7.1
   Compiling strum v0.28.0
   Compiling plenty-crypto v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-crypto)
   Compiling p521 v0.14.1
   Compiling p384 v0.14.0
   Compiling rust-embed-utils v8.14.0
   Compiling lyon_extra v1.1.0
   Compiling vtable-macro v0.5.2 (/home/runner/work/plenty-talk/slint/helper_crates/vtable/macro)
   Compiling hpke v0.15.3
   Compiling i-slint-compiler v1.20.0 (/home/runner/work/plenty-talk/slint/internal/compiler)
   Compiling vtable v0.5.2 (/home/runner/work/plenty-talk/slint/helper_crates/vtable)
   Compiling ureq v3.6.1
   Compiling i18n-embed v0.16.0
   Compiling android-activity v0.6.2
   Compiling cookie-factory v0.3.3
   Compiling parley v0.13.0
   Compiling rand v0.10.5
   Compiling salsa20 v0.11.0
   Compiling pbkdf2 v0.13.0
   Compiling secrecy v0.10.3
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core-macros)
   Compiling proc-macro-error3 v3.2.0
   Compiling age-core v0.13.0
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core)
   Compiling i18n-embed-fl v0.10.1
   Compiling scrypt v0.12.0
   Compiling skia-safe v0.157.0
   Compiling plenty-sync v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-sync)
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling symphonia-format-riff v0.6.1
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling ecb v0.2.1
   Compiling cbc v0.2.1
   Compiling aes v0.9.4
   Compiling md-5 v0.11.0
   Compiling zip v9.10.1
   Compiling lopdf v0.48.0
   Compiling symphonia v0.6.1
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
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling plenty-privacy v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
   Compiling plenty-ui v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling plenty-audio v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-backup v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/build)
   Compiling plenty-store v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-talk v0.25.0 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling plenty-shell v0.34.9 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/macros)
   Compiling talk v0.25.0 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
error: failed to run custom build command for `plenty-talk v0.25.0 (/home/runner/work/plenty-talk/plenty-talk/crates/app)`

Caused by:
  process didn't exit successfully: `/home/runner/work/plenty-talk/plenty-talk/crates/app/target/release/build/plenty-talk/5b565c6b2280fb4f/out/build_script_build` (exit status: 1)
  --- stderr
  error: The `accessible-role` property must be a constant expression
     --> /home/runner/work/plenty-talk/plenty-talk/crates/app/ui/app.slint:942:42
      |
  942 |                         accessible-role: b.status-failed ? AccessibleRole.button : AccessibleRole.text;
      |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  ["/home/runner/work/plenty-talk/plenty-talk/crates/app/ui/app.slint:942: The `accessible-role` property must be a constant expression"]
warning: build failed, waiting for other jobs to finish...
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
