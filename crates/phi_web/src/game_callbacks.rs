use wasm_bindgen::prelude::*;

use crate::game_error::GameError;

#[wasm_bindgen]
extern "C" {
    /// The functions of the page that get the events of a running game.
    #[wasm_bindgen(typescript_type = "GameCallbacks")]
    #[derive(Clone)]
    pub type GameCallbacks;

    #[wasm_bindgen(method, catch, js_name = onError)]
    fn on_error(this: &GameCallbacks, error: JsValue) -> Result<(), JsValue>;
}

impl GameCallbacks {
    /// Gives the error to `onError`. If `onError` throws, the console shows what it threw.
    pub(crate) fn report(&self, error: GameError) {
        if let Err(thrown) = self.on_error(error.into()) {
            web_sys::console::error_2(&"onError failed:".into(), &thrown);
        }
    }
}
