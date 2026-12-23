use std::fmt::{self, Write as _};
use std::sync::atomic::{AtomicUsize, Ordering};

use tracing::field::{Field, Visit};
use tracing::level_filters::LevelFilter;
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};
use wasm_bindgen::prelude::*;

/// The names of the levels that a page can ask for, in the order of `LEVEL`.
const LEVELS: [(&str, LevelFilter); 4] = [
    ("warn", LevelFilter::WARN),
    ("info", LevelFilter::INFO),
    ("debug", LevelFilter::DEBUG),
    ("trace", LevelFilter::TRACE),
];

/// The index in `LEVELS` of the level of the console log.
static LEVEL: AtomicUsize = AtomicUsize::new(0);

fn level() -> LevelFilter {
    LEVELS[LEVEL.load(Ordering::Relaxed)].1
}

/// Writes the tracing events of the engine to the console of the browser. It keeps no spans.
///
/// tracing-wasm, which Bevy uses, has had no release since 2021 and writes performance marks
/// for each span. tracing-web needs the fmt layer of tracing-subscriber in each engine.
struct ConsoleLog;

impl Subscriber for ConsoleLog {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.is_event() && level() >= *metadata.level()
    }

    fn max_level_hint(&self) -> Option<LevelFilter> {
        Some(level())
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let metadata = event.metadata();
        let mut line = Line::default();
        event.record(&mut line);
        let text = format!("{}: {}{}", metadata.target(), line.message, line.fields);
        let text = JsValue::from_str(&text);
        match *metadata.level() {
            Level::ERROR => web_sys::console::error_1(&text),
            Level::WARN => web_sys::console::warn_1(&text),
            Level::INFO => web_sys::console::info_1(&text),
            _ => web_sys::console::debug_1(&text),
        }
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

#[derive(Default)]
struct Line {
    message: String,
    fields: String,
}

impl Visit for Line {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.record_debug(field, &format_args!("{value}"));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        // A String has no error, so the results are not used.
        if field.name() == "message" {
            let _ = write!(self.message, "{value:?}");
        } else {
            let _ = write!(self.fields, " {}={value:?}", field.name());
        }
    }
}

/// Sets the console log as the global subscriber of this engine, at the warn level.
#[wasm_bindgen(start)]
fn write_log_to_console() {
    // The subscriber is set one time, when the page loads the engine module.
    let _ = tracing::subscriber::set_global_default(ConsoleLog);
}

/// Shows the lines of the engine down to this level: `warn` (the default), `info`, `debug` or
/// `trace`. An unknown name gives a warning, and the level does not change.
#[wasm_bindgen(js_name = setLogLevel)]
pub fn set_log_level(name: &str) {
    let Some(index) = LEVELS.iter().position(|(level, _)| *level == name) else {
        tracing::warn!(
            "The page asks for the unknown log level {name:?}. The levels are warn, info, debug \
             and trace"
        );
        return;
    };
    LEVEL.store(index, Ordering::Relaxed);
    // tracing keeps the result of `max_level_hint` and of `enabled` for each call site.
    tracing::callsite::rebuild_interest_cache();
}
