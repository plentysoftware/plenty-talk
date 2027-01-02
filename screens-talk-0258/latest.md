# screens-talk-0258: failure

- commit: cce57e0312f52bdd27ed2947ba7cbcf0b39b1dbb
- ref: talk-0258
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/53237532992
- pictures: in the run's downloads (14 days)
- time: 2027-01-02T02:52:51Z

## Errors
```
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
   Compiling rten v0.28.0
   Compiling plenty-ui v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui)
   Compiling plenty-audio v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-audio)
   Compiling plenty-backup v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/build)
   Compiling rten-imageproc v0.28.0
   Compiling rten-sequence v0.28.0
   Compiling plenty-talk v0.25.7 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling plenty-transcribe v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/macros)
   Compiling talk v0.25.7 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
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
   Compiling ocrs v0.14.0
   Compiling plenty-ocr v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ocr)
   Compiling rusqlite v0.43.0
   Compiling plenty-store v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-shell v0.35.3 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling talk-logic v0.25.7 (/home/runner/work/plenty-talk/plenty-talk/crates/logic)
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
