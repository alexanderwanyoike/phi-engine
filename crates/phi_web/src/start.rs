use phi_engine::script::ScriptSource;
use phi_engine::{start_in_canvas, LoadedProject};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::HtmlCanvasElement;

use crate::captured_keys::captured_keys;
use crate::game_callbacks::GameCallbacks;
use crate::game_error::GameError;
use crate::game_files::{read_game_files, GameFiles};
use crate::game_handle::GameHandle;
use crate::page_listener::PageListener;
use crate::page_report::PageReport;
use crate::panic_report::report_panics_to;

#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = r#"
export interface GameFiles {
  /** The text of phi.toml. */
  manifest: string;
  /** The text of each scene by project path, with the entry scene. */
  scenes: Record<string, string>;
}

export interface GameError extends Error {
  kind: "missing-file" | "no-graphics" | "script" | "engine";
}

export interface GameCallbacks {
  /** Gets an error that stops the game after the start. */
  onError(error: GameError): void;
}
"#;

/// Starts a game in the canvas. The page must load the script bundle of the game before.
///
/// The promise gives the game when its graphics are ready. It rejects with a `GameError` when
/// the game cannot start. After the start, `onError` gets each error that stops the game.
#[wasm_bindgen]
pub async fn start(
    canvas: HtmlCanvasElement,
    files: GameFiles,
    callbacks: GameCallbacks,
) -> Result<GameHandle, JsValue> {
    report_panics_to(&callbacks);
    let (manifest, scenes) = read_game_files(&files)?;
    let project = LoadedProject::from_sources(&manifest, scenes, ScriptSource::Page)
        .map_err(GameError::from)?;
    let app = project.build_app(true).map_err(GameError::from)?;
    let (report, started) = PageReport::new(callbacks);
    let control = start_in_canvas(
        app,
        project.window_config(),
        canvas,
        PageListener::new(report),
    )
    .map_err(GameError::from)?;
    JsFuture::from(started).await?;
    Ok(GameHandle::new(
        control,
        captured_keys(&project.manifest.input),
    ))
}
