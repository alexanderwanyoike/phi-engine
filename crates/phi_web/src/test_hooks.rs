//! The hooks of the browser tests. `phi build --web` leaves them out, and a test page builds
//! the engine with the `test_hooks` feature (`scripts/build-web-test-hooks.sh`).

use js_sys::{Promise, Uint8Array, JSON};
use phi_engine::core::App;
use phi_engine::render::WindowedRenderer;
use phi_engine::script::ScriptRuntime;
use phi_engine::{start_stepped_in_canvas, GameState, ReplayInput};
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

use crate::error_kind::ErrorKind;
use crate::game_callbacks::GameCallbacks;
use crate::game_error::GameError;
use crate::game_files::GameFiles;
use crate::game_handle::GameHandle;
use crate::settle::Settle;
use crate::start::start_with;

#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = r#"
/** The synthetic input of one fixed update, as ReplayInput in phi_engine. */
export interface ReplayInput {
  axes?: Record<string, number>;
  actions?: Record<string, boolean>;
}

/** The values that a replay compares, as GameState in phi_engine. */
export interface GameState {
  positions: Record<string, [number, number, number]>;
  lights: Record<string, number>;
  bars: number[];
  status: string;
}
"#;

/// Starts a game as `start` does, but the game takes no steps of its own. Only `stepFixed`
/// steps it, so that each fixed update gets the input of a replay.
#[wasm_bindgen(js_name = startStepped, unchecked_return_type = "Promise<GameHandle>")]
pub fn start_stepped(
    canvas: HtmlCanvasElement,
    files: GameFiles,
    callbacks: GameCallbacks,
) -> Promise {
    start_with(start_stepped_in_canvas, canvas, files, callbacks)
}

#[wasm_bindgen]
impl GameHandle {
    /// Gives the game only this synthetic input, and steps one fixed update. The promise
    /// rejects with the script error when a script fails.
    #[wasm_bindgen(js_name = stepFixed, unchecked_return_type = "Promise<void>")]
    pub fn step_fixed(
        &self,
        #[wasm_bindgen(unchecked_param_type = "ReplayInput")] input: &JsValue,
    ) -> Promise {
        let input = match read_input(input) {
            Ok(input) => input,
            Err(error) => {
                let (settle, promise) = Settle::new();
                settle.reject(error);
                return promise;
            }
        };
        self.run_hook(move |app, _, settle| {
            input.step_fixed(app);
            let error = app
                .world
                .get_resource::<ScriptRuntime>()
                .and_then(ScriptRuntime::first_error);
            match error {
                Some(error) => settle.reject(GameError::new(ErrorKind::Script, error)),
                None => settle.resolve(&JsValue::UNDEFINED),
            }
        })
    }

    /// The values of the game that a replay compares.
    #[wasm_bindgen(unchecked_return_type = "Promise<GameState>")]
    pub fn state(&self) -> Promise {
        self.run_hook(|app, _, settle| {
            let text = serde_json::to_string(&GameState::of(&app.world))
                .expect("a GameState has only text keys, numbers and text");
            settle.resolve(&JSON::parse(&text).expect("serde_json writes valid JSON"));
        })
    }

    /// Draws a frame and reads it back from the GPU, as a PNG file. The promise settles at the
    /// submit of a later frame, when the GPU has copied the frame.
    #[wasm_bindgen(unchecked_return_type = "Promise<Uint8Array>")]
    pub fn capture(&self) -> Promise {
        self.run_hook(|app, renderer, settle| {
            renderer.capture(&mut app.world, move |png| match png {
                Ok(png) => settle.resolve(&Uint8Array::from(png.as_slice())),
                Err(error) => settle.reject(GameError::new(ErrorKind::Engine, error.to_string())),
            });
        })
    }

    /// Runs the hook on the game. The promise rejects if the game has stopped.
    fn run_hook(
        &self,
        hook: impl FnOnce(&mut App, &mut WindowedRenderer, Settle) + 'static,
    ) -> Promise {
        let (settle, promise) = Settle::new();
        let stopped = settle.clone();
        let sent = self
            .control()
            .run_test_hook(Box::new(move |app, renderer| hook(app, renderer, settle)));
        if let Err(error) = sent {
            stopped.reject(GameError::new(ErrorKind::Engine, error.to_string()));
        }
        promise
    }
}

fn read_input(value: &JsValue) -> Result<ReplayInput, GameError> {
    let invalid = |reason: String| {
        GameError::new(
            ErrorKind::Engine,
            format!("the input of stepFixed is not a ReplayInput: {reason}"),
        )
    };
    let text = JSON::stringify(value)
        .map_err(|thrown| invalid(format!("JSON.stringify threw {thrown:?}")))?
        .as_string()
        .ok_or_else(|| invalid("it has no JSON text".to_owned()))?;
    serde_json::from_str(&text).map_err(|error| invalid(error.to_string()))
}
