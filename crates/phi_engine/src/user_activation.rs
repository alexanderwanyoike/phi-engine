use wasm_bindgen::JsValue;
use web_sys::{Document, UserActivation};

/// `None` in an old browser, which does not tell about a click.
pub(crate) fn user_activation(document: &Document) -> Option<UserActivation> {
    let activation = document.default_view()?.navigator().user_activation();
    let value: &JsValue = activation.as_ref();
    (!value.is_undefined() && !value.is_null()).then_some(activation)
}

/// Whether the player clicked or pressed a key so recently that the browser lets the page ask
/// for the pointer lock or for fullscreen.
pub(crate) fn has_user_activation(document: &Document) -> bool {
    user_activation(document).is_some_and(|activation| activation.is_active())
}
