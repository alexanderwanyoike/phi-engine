//! The hooks of the browser tests. `phi build --web` leaves them out, and a test page builds
//! the engine with the `test_hooks` feature (`scripts/build-web-test-hooks.sh`).

use std::io::Cursor;

use js_sys::{Promise, Reflect, Uint8Array, JSON};
use phi_engine::asset::{AssetPath, AssetServer, ReadError};
use phi_engine::audio::{AudioOutput, AudioState, AudioStats};
use phi_engine::core::App;
use phi_engine::render::{with_current_frame, FrameRenderer};
use phi_engine::script::ScriptRuntime;
use phi_engine::{
    start_stepped_in_canvas, wait_for_browser_frame, FetchReader, GameControl, GameState,
    HostError, ReplayInput, ReplayStep,
};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{future_to_promise, JsFuture};
use web_sys::HtmlCanvasElement;

use crate::error_kind::ErrorKind;
use crate::game_callbacks::GameCallbacks;
use crate::game_error::GameError;
use crate::game_files::GameFiles;
use crate::game_handle::GameHandle;
use crate::settle::Settle;
use crate::start::start_with;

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
    #[wasm_bindgen(js_name = readAsset, unchecked_return_type = "Promise<Uint8Array>")]
    pub fn read_asset(&self, path: String) -> Promise {
        let reader = FetchReader::new(self.asset_paths().clone());
        future_to_promise(async move {
            let path = AssetPath::new(&path).map_err(|error| {
                JsValue::from(GameError::new(ErrorKind::Engine, error.to_string()))
            })?;
            let bytes = reader.read_for_test(&path).await.map_err(|error| {
                JsValue::from(match error {
                    ReadError::Missing => GameError::missing_file(&path.to_string()),
                    _ => GameError::new(ErrorKind::Engine, format!("{path}: {error}")),
                })
            })?;
            Ok(Uint8Array::from(bytes.as_slice()).into())
        })
    }

    /// Gives the game only this synthetic input, and steps one fixed update. The promise
    /// rejects with the script error when a script fails.
    #[wasm_bindgen(js_name = stepFixed, unchecked_return_type = "Promise<void>")]
    pub fn step_fixed(&self, input: &JsValue) -> Promise {
        let input = match read_input(input) {
            Ok(input) => input,
            Err(error) => return Promise::reject(&error.into()),
        };
        let control = self.control().clone();
        future_to_promise(async move {
            loop {
                let attempt = replay_attempt(&control, input.clone()).map_err(JsValue::from)?;
                let complete = JsFuture::from(attempt).await?;
                if complete.as_bool() == Some(true) {
                    return Ok(JsValue::UNDEFINED);
                }
                wait_for_browser_frame().await.map_err(|error| {
                    JsValue::from(GameError::new(ErrorKind::Engine, error.to_string()))
                })?;
            }
        })
    }

    /// Holds the next load of this file of the game, as a slow file does. A file that is loaded
    /// already gives no load to hold, so the promise rejects.
    #[wasm_bindgen(js_name = holdAsset, unchecked_return_type = "Promise<void>")]
    pub fn hold_asset(&self, path: String) -> Promise {
        self.run_hook(move |app, _, settle| {
            let path = match AssetPath::new(&path) {
                Ok(path) => path,
                Err(error) => {
                    return settle.reject(GameError::new(ErrorKind::Engine, error.to_string()))
                }
            };
            match app.world.get_resource_mut::<AssetServer>() {
                Some(server) => {
                    server.hold([path.clone()]);
                    if server.is_holding() {
                        settle.resolve(&JsValue::UNDEFINED);
                    } else {
                        let message = format!("{path} does not load, so the hook cannot hold it");
                        settle.reject(GameError::new(ErrorKind::Engine, message));
                    }
                }
                None => settle.reject(GameError::new(ErrorKind::Engine, "the game has no assets")),
            }
        })
    }

    /// Game state for replay tests and audio playback observations.
    #[wasm_bindgen(unchecked_return_type = "Promise<object>")]
    pub fn state(&self) -> Promise {
        self.run_hook(|app, _, settle| {
            let text = serde_json::to_string(&GameState::of(&app.world))
                .expect("a GameState has only text keys, numbers and text");
            let state = JSON::parse(&text).expect("serde_json writes valid JSON");
            let audio = app
                .world
                .get_resource::<AudioStats>()
                .cloned()
                .unwrap_or_default();
            let audio = serde_json::to_string(&audio).expect("audio stats are serializable");
            set_json_field(&state, "audio", &audio);
            settle.resolve(&state);
        })
    }

    /// The result of the `audio.state` tool.
    #[wasm_bindgen(js_name = audioState, unchecked_return_type = "Promise<object>")]
    pub fn audio_state(&self) -> Promise {
        self.run_hook(|app, _, settle| {
            let text = serde_json::to_string(&AudioState::read(&app.world))
                .expect("the audio state is serializable");
            settle.resolve(&JSON::parse(&text).expect("serde_json writes valid JSON"));
        })
    }

    /// The file frames that each pulled Ogg passed, for a check against the audio clock.
    #[wasm_bindgen(js_name = pulledFrames, unchecked_return_type = "Promise<number[]>")]
    pub fn pulled_frames(&self) -> Promise {
        self.run_hook(|app, _, settle| {
            let frames = app
                .world
                .get_resource::<AudioOutput>()
                .map(AudioOutput::pulled_frames)
                .unwrap_or_default();
            let text = serde_json::to_string(&frames).expect("frame counts are serializable");
            settle.resolve(&JSON::parse(&text).expect("serde_json writes valid JSON"));
        })
    }

    /// Draws a frame and gives it as a PNG file once the renderer has copied the frame.
    #[wasm_bindgen(unchecked_return_type = "Promise<Uint8Array>")]
    pub fn capture(&self) -> Promise {
        self.run_hook(|app, renderer, settle| {
            with_current_frame(&mut app.world, |frame, fonts| {
                renderer.capture(
                    frame,
                    fonts,
                    Box::new(move |image| {
                        let png = image
                            .map_err(|error| GameError::new(ErrorKind::Engine, error.to_string()))
                            .and_then(|image| {
                                let mut bytes = Cursor::new(Vec::new());
                                image
                                    .write_to(&mut bytes, image::ImageFormat::Png)
                                    .map_err(|error| {
                                        GameError::new(ErrorKind::Engine, error.to_string())
                                    })?;
                                Ok(bytes.into_inner())
                            });
                        match png {
                            Ok(bytes) => settle.resolve(&Uint8Array::from(bytes.as_slice())),
                            Err(error) => settle.reject(error),
                        }
                    }),
                );
            });
        })
    }

    /// Runs the hook on the game. The promise rejects if the game has stopped.
    fn run_hook(
        &self,
        hook: impl FnOnce(&mut App, &mut dyn FrameRenderer<Error = HostError>, Settle) + 'static,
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

/// Adds a field to the replay state from its JSON text. The replay state keeps the original f32
/// serialization that the desktop replay compares.
fn set_json_field(state: &JsValue, key: &str, json: &str) {
    let value = JSON::parse(json).expect("serde_json writes valid JSON");
    let added = Reflect::set(state, &JsValue::from_str(key), &value)
        .expect("the replay state is a plain object");
    assert!(added, "the replay state accepts the {key} field");
}

fn replay_attempt(control: &GameControl, input: ReplayInput) -> Result<Promise, GameError> {
    let (settle, promise) = Settle::new();
    control
        .run_test_hook(Box::new(move |app, _| {
            let result = input.try_step_fixed(app);
            let error = app
                .world
                .get_resource::<ScriptRuntime>()
                .and_then(ScriptRuntime::first_error);
            match error {
                Some(error) => settle.reject(GameError::new(ErrorKind::Script, error)),
                None => settle.resolve(&JsValue::from_bool(result == ReplayStep::Complete)),
            }
        }))
        .map_err(|error| GameError::new(ErrorKind::Engine, error.to_string()))?;
    Ok(promise)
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
