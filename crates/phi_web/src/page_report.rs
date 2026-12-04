use std::cell::{Cell, RefCell};
use std::rc::Rc;

use js_sys::{Function, Promise};
use wasm_bindgen::JsValue;

use crate::game_callbacks::GameCallbacks;
use crate::game_error::GameError;
use crate::game_handle::GameHandle;

/// Gives the result of one game to the page. Until the start, it settles the start promise.
/// After the start, `onError` gets each error.
pub(crate) struct PageReport {
    start: RefCell<Option<(Function, Function)>>,
    // A CPU renderer can be ready before start_in_canvas returns its handle.
    ready: Cell<bool>,
    handle: RefCell<Option<GameHandle>>,
    callbacks: GameCallbacks,
}

impl PageReport {
    /// The report, and the promise that settles when the game starts or fails to start.
    pub(crate) fn new(callbacks: GameCallbacks) -> (Rc<Self>, Promise) {
        let mut start = None;
        let promise = Promise::new(&mut |resolve, reject| start = Some((resolve, reject)));
        let report = Self {
            start: RefCell::new(start),
            ready: Cell::new(false),
            handle: RefCell::new(None),
            callbacks,
        };
        (Rc::new(report), promise)
    }

    /// Keeps the handle that the start promise gives when the graphics are ready.
    pub(crate) fn set_handle(&self, handle: GameHandle) {
        self.handle.replace(Some(handle));
        self.resolve_start();
    }

    /// Records that the renderer is ready.
    pub(crate) fn started(&self) {
        self.ready.set(true);
        self.resolve_start();
    }

    fn resolve_start(&self) {
        if !self.ready.get() {
            return;
        }
        let Some(handle) = self.handle.take() else {
            return;
        };
        if let Some((resolve, _)) = self.start.take() {
            resolve
                .call1(&JsValue::UNDEFINED, &handle.into())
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
