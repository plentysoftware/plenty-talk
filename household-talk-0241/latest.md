# household-talk-0241: failure

- commit: 428af205bd6658219b8e26ade1e7311d3917fe98
- ref: talk-0241
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/51071482219
- time: 2026-12-22T13:42:16Z

## Errors
```
error: could not compile `talk-logic` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
   Compiling hkdf v0.12.4
   Compiling pbkdf2 v0.12.2
   Compiling symphonia-common v0.6.1
   Compiling simd_cesu8 v1.2.1
   Compiling sha1 v0.10.7
   Compiling aead v0.6.1
   Compiling android-activity v0.6.2
   Compiling cmake v0.1.58
   Compiling const-field-offset-macro v0.2.1 (/home/runner/work/plenty-talk/slint/helper_crates/const-field-offset/macro)
   Compiling i-slint-compiler v1.20.0 (/home/runner/work/plenty-talk/slint/internal/compiler)
   Compiling whisper-rs-sys v0.15.0
   Compiling const-field-offset v0.2.1 (/home/runner/work/plenty-talk/slint/helper_crates/const-field-offset)
   Compiling libsqlite3-sys v0.39.1
   Compiling skrifa v0.50.0
   Compiling parley_engine v0.13.0
   Compiling swash v0.2.11
   Compiling plenty-crypto v0.34.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-crypto)
   Compiling chacha20poly1305 v0.11.0
   Compiling jni v0.22.5
   Compiling x-wing v0.1.1
   Compiling url v2.5.9
   Compiling futures v0.3.34
   Compiling parking_lot v0.12.5
   Compiling fluent v0.17.0
   Compiling rust-embed v8.14.0
   Compiling turboshake v0.7.1
   Compiling iana-time-zone v0.1.65
   Compiling p521 v0.14.1
   Compiling p384 v0.14.0
   Compiling arc-swap v1.9.5
   Compiling encoding_rs v0.8.44
   Compiling nom v8.0.0
   Compiling vtable-macro v0.5.2 (/home/runner/work/plenty-talk/slint/helper_crates/vtable/macro)
   Compiling proc-macro-error-attr3 v3.1.1
   Compiling alloc-no-stdlib v2.0.4
   Compiling ureq v3.6.0
   Compiling alloc-stdlib v0.2.4
   Compiling proc-macro-error3 v3.1.1
   Compiling hpke v0.15.3
   Compiling vtable v0.5.2 (/home/runner/work/plenty-talk/slint/helper_crates/vtable)
   Compiling i18n-embed v0.16.0
   Compiling chrono v0.4.46
   Compiling cookie-factory v0.3.3
   Compiling parley v0.13.0
   Compiling rand v0.10.5
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-talk/slint/internal/renderers/skia)
   Compiling plenty-protocol v0.34.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-protocol)
   Compiling unicode-normalization v0.1.26
   Compiling salsa20 v0.11.0
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core-macros)
   Compiling pbkdf2 v0.13.0
   Compiling sys-locale v0.3.2
   Compiling secrecy v0.10.3
   Compiling unicode-properties v0.1.5
   Compiling bech32 v0.12.0
   Compiling io_tee v0.1.1
   Compiling strsim v0.11.1
   Compiling multiversion_no_op v1.0.0
   Compiling core_detect v1.0.0
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-talk/slint/internal/core)
   Compiling symphonia-format-riff v0.6.1
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/android-activity)
   Compiling zip v9.10.0
   Compiling i18n-embed-fl v0.10.1
   Compiling age-core v0.13.0
   Compiling stringprep v0.1.5
   Compiling scrypt v0.12.0
   Compiling plenty-sync v0.34.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-sync)
   Compiling skia-safe v0.157.0
   Compiling brotli-decompressor v5.0.3
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling ecb v0.2.1
   Compiling cbc v0.2.1
   Compiling aes v0.9.4
   Compiling md-5 v0.11.0
   Compiling weezl v0.2.1
   Compiling rangemap v1.10.0
   Compiling rusqlite v0.41.1
   Compiling lopdf v0.48.0
   Compiling symphonia v0.6.1
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling age v0.13.0
   Compiling plenty-pdf v0.34.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-pdf)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling md-5 v0.10.6
   Compiling plenty-photo v0.34.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-photo)
   Compiling plenty-ui v0.34.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-privacy v0.34.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
   Compiling plenty-audio v0.34.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-store v0.34.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-backup v0.34.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/build)
   Compiling plenty-shell v0.34.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling plenty-talk v0.24.1 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling whisper-rs v0.16.0
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/macros)
   Compiling plenty-transcribe v0.34.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling talk v0.24.1 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
   Compiling talk-logic v0.24.1 (/home/runner/work/plenty-talk/plenty-talk/crates/logic)
error[E0599]: no method named `iter` found for opaque type `impl DoubleEndedIterator + std::iter::Iterator<Item = &str> + ExactSizeIterator` in the current scope
  --> /home/runner/work/plenty-talk/plenty-talk/crates/logic/src/takeover.rs:51:48
   |
51 |     let names: Vec<String> = st.column_names().iter().map(|s| s.to_string()).collect();
   |                                                ^^^^
   |
help: there is a method `filter` with a similar name, but with different arguments
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:952:4

For more information about this error, try `rustc --explain E0599`.
error: could not compile `talk-logic` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
