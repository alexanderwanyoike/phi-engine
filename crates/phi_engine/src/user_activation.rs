use wasm_bindgen::JsValue;
use web_sys::Document;

/// Whether the player clicked or pressed a key so recently that the browser lets the page ask
/// for the pointer lock or for fullscreen.
pub(crate) fn has_user_activation(document: &Document) -> bool {
    document.default_view().is_some_and(|window| {
        let activation = window.navigator().user_activation();
        let value: &JsValue = activation.as_ref();
        !value.is_undefined() && !value.is_null() && activation.is_active()
    })
}
