//! Captures the log of a test.
//!
//! The first capture of a test program sets an empty global subscriber for the whole program.
//! After that, `tracing_subscriber::fmt().try_init()` in the same program fails, so a game that a
//! test starts after a capture writes no log.

use std::io::Write;
use std::sync::{Arc, Mutex, Once};

use tracing::{Level, Subscriber};

/// Runs `run` with `subscriber` as the default subscriber of this thread.
pub fn with_default<S, T>(subscriber: S, run: impl FnOnce() -> T) -> T
where
    S: Subscriber + Send + Sync + 'static,
{
    set_global_default();
    tracing::subscriber::with_default(subscriber, run)
}

/// docs/ARCHITECTURE.md (phi_test_log) gives the reason for the global subscriber.
fn set_global_default() {
    static GLOBAL: Once = Once::new();
    GLOBAL.call_once(|| {
        // A test that starts a game can set a global subscriber first. Then tracing asks that
        // subscriber and the capture together, and the capture still gets its lines.
        let _ = tracing::subscriber::set_global_default(tracing_subscriber::registry());
    });
}

/// The text that `run` logs on this thread at INFO and above, with no time and no colours.
pub fn log_text(run: impl FnOnce()) -> String {
    log_text_at(Level::INFO, run)
}

/// The text that `run` logs on this thread at `level` and above, with no time and no colours.
pub fn log_text_at(level: Level, run: impl FnOnce()) -> String {
    let text = Text::default();
    let writer = text.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(level)
        .without_time()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    with_default(subscriber, run);
    let bytes = text.0.lock().unwrap().clone();
    String::from_utf8(bytes).expect("the log is UTF-8")
}

#[derive(Clone, Default)]
struct Text(Arc<Mutex<Vec<u8>>>);

impl Write for Text {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
