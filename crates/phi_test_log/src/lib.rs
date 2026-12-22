//! Captures the log of a test.

use std::io::Write;
use std::sync::{Arc, Mutex};

use tracing::{Level, Subscriber};

/// Runs `run` with `subscriber` as the default subscriber of this thread.
pub fn with_default<S, T>(subscriber: S, run: impl FnOnce() -> T) -> T
where
    S: Subscriber + Send + Sync + 'static,
{
    tracing::subscriber::with_default(subscriber, run)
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
