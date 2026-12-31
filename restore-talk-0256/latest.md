# restore-talk-0256: failure

- commit: eb6134b68feddd698ded394219b370807c631067
- ref: talk-0256
- run: https://github.com/plentysoftware/plenty-talk/actions/runs/52872006007
- pictures: in the run's downloads (14 days)
- time: 2026-12-31T00:50:42Z

## Errors
```
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
   Compiling plenty-backup v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-backup)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/build)
   Compiling plenty-talk v0.25.5 (/home/runner/work/plenty-talk/plenty-talk/crates/app)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/macros)
   Compiling talk v0.25.5 (/home/runner/work/plenty-talk/plenty-talk/crates/talk)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling slint v1.20.0 (/home/runner/work/plenty-talk/slint/api/rs/slint)
warning: plenty-talk@0.25.5: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:326:13
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 326 |             viewport-width: self.visible-width;
warning: plenty-talk@0.25.5:     |             ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:327:13
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 327 |             viewport-height: root.whole-scrolls ? max(self.visible-height, box.preferred-height) : self.visible-height;
warning: plenty-talk@0.25.5:     |             ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:330:31
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 330 |                 height: whole.viewport-height;
warning: plenty-talk@0.25.5:     |                               ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:329:30
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 329 |                 width: whole.viewport-width;
warning: plenty-talk@0.25.5:     |                              ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:374:25
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 374 |                         viewport-width: max(self.width, chips.preferred-width);
warning: plenty-talk@0.25.5:     |                         ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:375:25
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 375 |                         viewport-height: self.height;
warning: plenty-talk@0.25.5:     |                         ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/viewfinder.slint:121:17
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 121 |                 viewport-width: max(self.width, found-chips.preferred-width);
warning: plenty-talk@0.25.5:     |                 ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/viewfinder.slint:122:17
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 122 |                 viewport-height: self.height;
warning: plenty-talk@0.25.5:     |                 ^^^^^^^^^^^^^^^
   Compiling whisper-rs v0.16.0
   Compiling plenty-transcribe v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-transcribe)
   Compiling rusqlite v0.43.0
   Compiling plenty-store v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-store)
   Compiling plenty-shell v0.35.2 (/home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-shell)
   Compiling talk-logic v0.25.5 (/home/runner/work/plenty-talk/plenty-talk/crates/logic)
error[E0425]: cannot find function `w` in this scope
   --> src/lists.rs:725:29
    |
725 |             win.set_message(w("talk_stats_off_done").into());
    |                             ^ not found in this scope
    |
note: similarly named function `tw` defined here
   --> /home/runner/work/plenty-talk/plenty-talk/crates/logic/src/lib.rs:75:1
    |
 75 | pub fn w(key: &str) -> String {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: a function with a similar name exists
    |
725 |             win.set_message(tw("talk_stats_off_done").into());
    |                             +
help: consider importing this function through its public re-export
    |
  5 + use crate::lists::tw;
    |

For more information about this error, try `rustc --explain E0425`.
warning: plenty-talk@0.25.5: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:326:13
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 326 |             viewport-width: self.visible-width;
warning: plenty-talk@0.25.5:     |             ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:327:13
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 327 |             viewport-height: root.whole-scrolls ? max(self.visible-height, box.preferred-height) : self.visible-height;
warning: plenty-talk@0.25.5:     |             ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:330:31
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 330 |                 height: whole.viewport-height;
warning: plenty-talk@0.25.5:     |                               ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/feedback.slint:329:30
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 329 |                 width: whole.viewport-width;
warning: plenty-talk@0.25.5:     |                              ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:374:25
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 374 |                         viewport-width: max(self.width, chips.preferred-width);
warning: plenty-talk@0.25.5:     |                         ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/menus.slint:375:25
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 375 |                         viewport-height: self.height;
warning: plenty-talk@0.25.5:     |                         ^^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5: The property 'viewport-width' has been deprecated: Please use 'content-width' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/viewfinder.slint:121:17
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 121 |                 viewport-width: max(self.width, found-chips.preferred-width);
warning: plenty-talk@0.25.5:     |                 ^^^^^^^^^^^^^^
warning: plenty-talk@0.25.5: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-talk@0.25.5:    --> /home/runner/work/plenty-talk/plenty-talk/plenty-core/crates/plenty-ui/ui/pieces/viewfinder.slint:122:17
warning: plenty-talk@0.25.5:     |
warning: plenty-talk@0.25.5: 122 |                 viewport-height: self.height;
warning: plenty-talk@0.25.5:     |                 ^^^^^^^^^^^^^^^
error: could not compile `plenty-talk` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
