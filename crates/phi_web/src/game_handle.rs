#[cfg(feature = "test_hooks")]
use std::collections::BTreeSet;

use phi_engine::GameControl;
use wasm_bindgen::prelude::*;

/// A game that runs in a page canvas.
#[wasm_bindgen]
pub struct GameHandle {
    control: GameControl,
    captured_keys: Vec<String>,
    #[cfg(feature = "test_hooks")]
    assets: BTreeSet<String>,
}

impl GameHandle {
    pub(crate) fn new(
        control: GameControl,
        captured_keys: Vec<String>,
        #[cfg(feature = "test_hooks")] assets: BTreeSet<String>,
    ) -> Self {
        Self {
            control,
            captured_keys,
            #[cfg(feature = "test_hooks")]
            assets,
        }
    }

    #[cfg(feature = "test_hooks")]
    pub(crate) fn asset_paths(&self) -> &BTreeSet<String> {
        &self.assets
    }

    #[cfg(feature = "test_hooks")]
    pub(crate) fn control(&self) -> &GameControl {
        &self.control
    }
}

#[wasm_bindgen]
impl GameHandle {
    /// Stops the game. The page cannot start another game until it loads again.
    pub fn stop(&self) {
        self.control.stop();
    }

    /// The `KeyboardEvent.code` values of the keys in the input map of the game.
    #[wasm_bindgen(js_name = capturedKeys)]
    pub fn captured_keys(&self) -> Vec<String> {
        self.captured_keys.clone()
    }
}
