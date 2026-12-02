use std::cell::RefCell;
use std::rc::Rc;

use js_sys::{Function, Promise};
use wasm_bindgen::JsValue;

use crate::game_callbacks::GameCallbacks;
use crate::game_error::GameError;

/// Gives the result of one game to the page. Until the start, it settles the start promise.
/// After the start, `onError` gets each error.
pub(crate) struct PageReport {
    start: RefCell<Option<(Function, Function)>>,
    callbacks: GameCallbacks,
}

impl PageReport {
    /// The report, and the promise that settles when the game starts or fails to start.
    pub(crate) fn new(callbacks: GameCallbacks) -> (Rc<Self>, Promise) {
        let mut start = None;
        let promise = Promise::new(&mut |resolve, reject| start = Some((resolve, reject)));
        let report = Self {
            start: RefCell::new(start),
            callbacks,
        };
        (Rc::new(report), promise)
    }

    pub(crate) fn started(&self, value: &JsValue) {
        if let Some((resolve, _)) = self.start.take() {
            resolve
                .call1(&JsValue::UNDEFINED, value)
                .expect("resolve does not throw");
        }
    }

    pub(crate) fn failed(&self, error: GameError) {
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
