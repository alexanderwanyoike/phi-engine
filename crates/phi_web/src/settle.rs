use js_sys::{Function, Promise};
use wasm_bindgen::JsValue;

use crate::game_error::GameError;

/// The functions that settle the promise of a test hook.
#[derive(Clone)]
pub(crate) struct Settle {
    resolve: Function,
    reject: Function,
}

impl Settle {
    pub(crate) fn new() -> (Self, Promise) {
        let mut functions = None;
        let promise = Promise::new(&mut |resolve, reject| functions = Some((resolve, reject)));
        let (resolve, reject) = functions.expect("Promise::new calls its function at once");
        (Self { resolve, reject }, promise)
    }

    pub(crate) fn resolve(&self, value: &JsValue) {
        self.resolve
            .call1(&JsValue::UNDEFINED, value)
            .expect("resolve does not throw");
    }

    pub(crate) fn reject(&self, error: GameError) {
        self.reject
            .call1(&JsValue::UNDEFINED, &error.into())
            .expect("reject does not throw");
    }
}
