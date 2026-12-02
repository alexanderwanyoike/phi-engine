use std::rc::Rc;

use phi_engine::{HostError, HostListener};
use wasm_bindgen::JsValue;

use crate::game_error::GameError;
use crate::page_report::PageReport;

/// Gives the start and the failures of the window host to the page report.
pub(crate) struct PageListener {
    report: Rc<PageReport>,
}

impl PageListener {
    pub(crate) fn new(report: Rc<PageReport>) -> Self {
        Self { report }
    }
}

impl HostListener for PageListener {
    fn started(&mut self) {
        self.report.started(&JsValue::UNDEFINED);
    }

    fn failed(&mut self, error: HostError) {
        self.report.failed(GameError::from(error));
    }
}
