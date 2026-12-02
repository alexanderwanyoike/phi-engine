use js_sys::{Function, Promise};
use phi_engine::{HostError, HostListener};
use wasm_bindgen::JsValue;

use crate::game_callbacks::GameCallbacks;
use crate::game_error::GameError;

/// Settles the start promise of the page, and then gives later errors to `onError`.
pub(crate) struct PageListener {
    start: Option<(Function, Function)>,
    callbacks: GameCallbacks,
}

impl PageListener {
    /// The listener, and the promise that settles when the game starts or fails to start.
    pub(crate) fn new(callbacks: GameCallbacks) -> (Self, Promise) {
        let mut start = None;
        let promise = Promise::new(&mut |resolve, reject| start = Some((resolve, reject)));
        let listener = Self { start, callbacks };
        (listener, promise)
    }
}

impl HostListener for PageListener {
    fn started(&mut self) {
        if let Some((resolve, _)) = self.start.take() {
            // A resolve function of a promise does not throw.
            resolve
                .call0(&JsValue::UNDEFINED)
                .expect("resolve does not throw");
        }
    }

    fn failed(&mut self, error: HostError) {
        let error = GameError::from(error);
        match self.start.take() {
            Some((_, reject)) => {
                reject
                    .call1(&JsValue::UNDEFINED, &error.into())
                    .expect("reject does not throw");
            }
            None => self.callbacks.report(error),
        }
    }
}
