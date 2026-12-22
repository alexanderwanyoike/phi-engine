use std::io::ErrorKind;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::DomException;

use crate::key_store::KeyStore;

/// The `localStorage` of the page. It asks the page for the object each time, because a browser
/// can block the storage at any time.
#[derive(Debug)]
pub(crate) struct PageStore;

impl PageStore {
    fn storage() -> Result<web_sys::Storage, ErrorKind> {
        web_sys::window()
            .ok_or(ErrorKind::Unsupported)?
            .local_storage()
            .map_err(|error| reason(&error))?
            .ok_or(ErrorKind::Unsupported)
    }
}

impl KeyStore for PageStore {
    fn keys(&self) -> Result<Vec<String>, ErrorKind> {
        let storage = Self::storage()?;
        let count = storage.length().map_err(|error| reason(&error))?;
        let keys = (0..count).filter_map(|index| storage.key(index).transpose());
        keys.collect::<Result<_, _>>()
            .map_err(|error| reason(&error))
    }

    fn get(&self, key: &str) -> Result<Option<String>, ErrorKind> {
        Self::storage()?
            .get_item(key)
            .map_err(|error| reason(&error))
    }

    fn set(&self, key: &str, value: &str) -> Result<(), ErrorKind> {
        Self::storage()?
            .set_item(key, value)
            .map_err(|error| reason(&error))
    }

    fn remove(&self, key: &str) -> Result<(), ErrorKind> {
        Self::storage()?
            .remove_item(key)
            .map_err(|error| reason(&error))
    }
}

fn reason(error: &JsValue) -> ErrorKind {
    let name = error.dyn_ref::<DomException>().map(DomException::name);
    match name.as_deref() {
        Some("QuotaExceededError") => ErrorKind::StorageFull,
        Some("SecurityError") => ErrorKind::PermissionDenied,
        _ => {
            tracing::warn!(?error, "The storage of the page gave an unknown error");
            ErrorKind::Other
        }
    }
}
