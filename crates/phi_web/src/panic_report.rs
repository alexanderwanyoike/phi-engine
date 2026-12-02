use std::cell::RefCell;
use std::sync::Once;

use crate::error_kind::ErrorKind;
use crate::game_callbacks::GameCallbacks;
use crate::game_error::GameError;

thread_local! {
    static CALLBACKS: RefCell<Option<GameCallbacks>> = const { RefCell::new(None) };
}

static HOOK: Once = Once::new();

/// Gives each Rust panic to the console and to `onError` of the last game that started.
pub(crate) fn report_panics_to(callbacks: &GameCallbacks) {
    CALLBACKS.with(|current| current.replace(Some(callbacks.clone())));
    HOOK.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            let message = info.to_string();
            web_sys::console::error_1(&message.as_str().into());
            CALLBACKS.with(|current| {
                // A panic while the callbacks change cannot report to them.
                if let Ok(callbacks) = current.try_borrow() {
                    if let Some(callbacks) = callbacks.as_ref() {
                        callbacks.report(GameError::new(ErrorKind::Engine, message));
                    }
                }
            });
        }));
    });
}
