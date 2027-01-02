# restore-talk-0258: failure

- commit: cce57e0312f52bdd27ed2947ba7cbcf0b39b1dbb
- ref: talk-0258
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/53237524447
- pictures: in the run's downloads (14 days)
- time: 2027-01-02T02:46:22Z

## Errors
```
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
    |         +++++++

warning: `i-slint-renderer-skia` (lib) generated 1 warning
   Compiling plenty-photo v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-photo)
   Compiling plenty-ui v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling plenty-privacy v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-privacy)
   Compiling plenty-audio v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-store v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-backup v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling plenty-talk v0.25.7 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling plenty-shell v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling plenty-transcribe v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling talk v0.25.7 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
   Compiling talk-logic v0.25.7 (/home/runner/work/plenty-talk/plenty-talk/crates/logic)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-talk/slint/internal/backends/selector)
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
   Compiling plenty-ocr v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ocr)
warning: plenty-talk@0.25.7: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:326:13
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 326 |             viewport-width: self.visible-width;
warning: plenty-talk@0.25.7:     |             ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:327:13
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 327 |             viewport-height: root.whole-scrolls ? max(self.visible-height, box.preferred-height) : self.visible-height;
warning: plenty-talk@0.25.7:     |             ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:330:31
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 330 |                 height: whole.viewport-height;
warning: plenty-talk@0.25.7:     |                               ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:329:30
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 329 |                 width: whole.viewport-width;
warning: plenty-talk@0.25.7:     |                              ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:374:25
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 374 |                         viewport-width: max(self.width, chips.preferred-width);
warning: plenty-talk@0.25.7:     |                         ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:375:25
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 375 |                         viewport-height: self.height;
warning: plenty-talk@0.25.7:     |                         ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/viewfinder.slint:121:17
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 121 |                 viewport-width: max(self.width, found-chips.preferred-width);
warning: plenty-talk@0.25.7:     |                 ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/viewfinder.slint:122:17
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 122 |                 viewport-height: self.height;
warning: plenty-talk@0.25.7:     |                 ^^^^^^^^^^^^^^^
warning: missing documentation for a module
   --> /home/runner/work/plenty-talk/plenty-talk/crates/logic/src/lists.rs:175:1
    |
175 | pub mod kind {
    | ^^^^^^^^^^^^
    |
    = note: requested on the command line with `-W missing-docs`

warning: `talk-logic` (lib) generated 1 warning
error[E0063]: missing fields `moves` and `some_on_phone` in initializer of `talk_logic::select::Facts`
   --> src/selecting.rs:136:13
    |
136 |             Facts {
    |             ^^^^^ missing `moves` and `some_on_phone`

For more information about this error, try `rustc --explain E0063`.
warning: plenty-talk@0.25.7: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:326:13
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 326 |             viewport-width: self.visible-width;
warning: plenty-talk@0.25.7:     |             ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:327:13
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 327 |             viewport-height: root.whole-scrolls ? max(self.visible-height, box.preferred-height) : self.visible-height;
warning: plenty-talk@0.25.7:     |             ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:330:31
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 330 |                 height: whole.viewport-height;
warning: plenty-talk@0.25.7:     |                               ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:329:30
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 329 |                 width: whole.viewport-width;
warning: plenty-talk@0.25.7:     |                              ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:374:25
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 374 |                         viewport-width: max(self.width, chips.preferred-width);
warning: plenty-talk@0.25.7:     |                         ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:375:25
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 375 |                         viewport-height: self.height;
warning: plenty-talk@0.25.7:     |                         ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/viewfinder.slint:121:17
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 121 |                 viewport-width: max(self.width, found-chips.preferred-width);
warning: plenty-talk@0.25.7:     |                 ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.7: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.7:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/viewfinder.slint:122:17
warning: plenty-talk@0.25.7:     |
warning: plenty-talk@0.25.7: 122 |                 viewport-height: self.height;
warning: plenty-talk@0.25.7:     |                 ^^^^^^^^^^^^^^^
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
