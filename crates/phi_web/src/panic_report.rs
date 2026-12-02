use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Once;

use crate::error_kind::ErrorKind;
use crate::game_error::GameError;
use crate::page_report::PageReport;

thread_local! {
    static REPORT: RefCell<Option<Rc<PageReport>>> = const { RefCell::new(None) };
}

static HOOK: Once = Once::new();

/// Gives each Rust panic to the console and to the report of the last game that started.
/// Before the start, the panic rejects the start promise. The hook calls only JavaScript, so
/// the page gets the error even though the engine cannot run after a panic.
pub(crate) fn report_panics_to(report: &Rc<PageReport>) {
    REPORT.with(|current| current.replace(Some(Rc::clone(report))));
    HOOK.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            let message = info.to_string();
            web_sys::console::error_1(&message.as_str().into());
            REPORT.with(|current| {
                // A panic while the report changes cannot use it.
                if let Ok(report) = current.try_borrow() {
                    if let Some(report) = report.as_ref() {
                        report.failed(GameError::new(ErrorKind::Engine, message));
                    }
                }
            });
        }));
    });
}
