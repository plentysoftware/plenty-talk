//! Work that waits for this window's first frame (0.25.3). Plenty Core's `first_frame` is drawn once for the whole
//! process, so on a warm start (Back, then open again, in the same process) everything given to it ran at once, on
//! threads beside the new window's first frame: the list read, the sync job, the family store's exchange. On the
//! emulator's two cores, drawn in software, Talk's warm first frame took about 1.5 times Phone's. Here each window
//! is waited for: [`new_window`] when one is made, [`drawn`] from its rendering notifier, and [`after`] for the work.
//! A window that never draws (a test, a window that never shows) lets its work go after Core's own wait.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

type Job = Box<dyn FnOnce() + Send + 'static>;

static DRAWN: AtomicBool = AtomicBool::new(false);
static WINDOW: AtomicU64 = AtomicU64::new(0);
static WAITING: Mutex<Vec<Job>> = Mutex::new(Vec::new());

/// A new window: work from now on waits for its first frame (or Core's wait, whichever is first).
pub(crate) fn new_window() {
    DRAWN.store(false, Ordering::SeqCst);
    let this = WINDOW.fetch_add(1, Ordering::SeqCst) + 1;
    let _ = std::thread::Builder::new()
        .name("talk-first-frame".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_millis(plenty_ui::first_frame::AT_MOST_MS));
            if WINDOW.load(Ordering::SeqCst) == this {
                drawn();
            }
        });
}

/// This window's frame is drawn: what waited starts (each on a thread of its own), and Core's own wait ends too.
/// Called for every frame; only the first one after [`new_window`] does anything.
pub(crate) fn drawn() {
    if DRAWN.swap(true, Ordering::SeqCst) {
        return;
    }
    if !plenty_ui::first_frame::drawn() {
        plenty_ui::first_frame::first_frame_drawn();
    }
    drain();
}

/// Runs `job` on a thread of its own once this window's first frame is drawn (at once, if it is).
pub(crate) fn after(job: impl FnOnce() + Send + 'static) {
    if DRAWN.load(Ordering::SeqCst) {
        run(Box::new(job));
        return;
    }
    if let Ok(mut w) = WAITING.lock() {
        w.push(Box::new(job));
    }
    // a second look: the frame may have been drawn while the job was put in
    if DRAWN.load(Ordering::SeqCst) {
        drain();
    }
}

fn drain() {
    let jobs: Vec<Job> = match WAITING.lock() {
        Ok(mut w) => std::mem::take(&mut *w),
        Err(_) => Vec::new(),
    };
    for job in jobs {
        run(job);
    }
}

fn run(job: Job) {
    let _ = std::thread::Builder::new()
        .name("talk-after-first-frame".into())
        .spawn(job);
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn a_second_window_waits_for_its_own_first_frame() {
        new_window();
        drawn();
        // the next window (a warm start): its work waits until it draws
        new_window();
        let (tx, rx) = mpsc::channel();
        after(move || tx.send(1).unwrap_or(()));
        assert!(
            rx.recv_timeout(Duration::from_millis(300)).is_err(),
            "waited"
        );
        drawn();
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)), Ok(1));
    }
}
