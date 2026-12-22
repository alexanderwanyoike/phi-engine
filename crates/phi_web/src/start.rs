use std::rc::Rc;

use js_sys::Promise;
use phi_engine::asset::AssetServer;
use phi_engine::core::App;
use phi_engine::script::{ScriptSource, SoundPaths};
use phi_engine::storage::{Storage, StorageTarget};
use phi_engine::{
    start_in_canvas, FetchReader, GameControl, HostError, LoadedProject, WindowConfig,
};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlCanvasElement;

use crate::captured_keys::captured_keys;
use crate::game_callbacks::GameCallbacks;
use crate::game_error::GameError;
use crate::game_files::{read_game_files, GameFiles};
use crate::game_handle::GameHandle;
use crate::page_listener::PageListener;
use crate::page_report::PageReport;
use crate::panic_report::{report_panics_to, restore_panic_report};

#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = r#"
export interface GameFiles {
  /** The text of phi.toml. */
  manifest: string;
  /** The text of each scene by project path, with the entry scene. */
  scenes: Record<string, string>;
  /** The text of each prefab by project path. */
  prefabs: Record<string, string>;
  /** The bytes of each font file of `[ui] fonts` by project path. */
  fonts: Record<string, Uint8Array>;
  /** The asset paths in the web build. */
  assets: string[];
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
/// The promise gives the game when the renderer submits its first frame. It rejects with a
/// `GameError` when the game cannot start, also after a Rust panic. After the start, `onError`
/// gets each error that stops the game.
#[wasm_bindgen(unchecked_return_type = "Promise<GameHandle>")]
pub fn start(canvas: HtmlCanvasElement, files: GameFiles, callbacks: GameCallbacks) -> Promise {
    start_with(start_in_canvas, canvas, files, callbacks)
}

/// The function of `phi_engine` that starts the window host in the canvas.
pub(crate) type StartIn =
    fn(App, WindowConfig, HtmlCanvasElement, PageListener) -> Result<GameControl, HostError>;

/// Starts a game as `start` does, with this start of the window host.
pub(crate) fn start_with(
    start_in: StartIn,
    canvas: HtmlCanvasElement,
    files: GameFiles,
    callbacks: GameCallbacks,
) -> Promise {
    let (report, started) = PageReport::new(callbacks);
    // The start runs after start() returns, so the page has the promise that a panic rejects.
    spawn_local(async move {
        let previous = report_panics_to(&report);
        match start_game(start_in, canvas, &files, &report).await {
            Ok(handle) => report.set_handle(handle),
            Err(error) => {
                restore_panic_report(previous);
                report.failed(error);
            }
        }
    });
    started
}

async fn start_game(
    start_in: StartIn,
    canvas: HtmlCanvasElement,
    files: &GameFiles,
    report: &Rc<PageReport>,
) -> Result<GameHandle, GameError> {
    let files = read_game_files(files)?;
    let project = LoadedProject::from_sources(
        &files.manifest,
        files.scenes,
        files.prefabs,
        files.fonts,
        ScriptSource::Page,
    )?;
    project.check_assets(&files.assets)?;
    #[cfg(feature = "test_hooks")]
    let hook_assets = files.assets.clone();
    let sound_paths = SoundPaths::new(files.assets.iter().cloned());
    let server = AssetServer::new(FetchReader::new(files.assets));
    let mut app = project.build_app_with_assets(false, server).await?;
    app.insert_resource(sound_paths);
    let name = &project.manifest.project.name;
    app.insert_resource(Storage::open(StorageTarget::Browser, name));
    let listener = PageListener::new(Rc::clone(report));
    let control = start_in(app, project.window_config(), canvas, listener)?;
    Ok(GameHandle::new(
        control,
        captured_keys(&project.manifest.input),
        #[cfg(feature = "test_hooks")]
        hook_assets,
    ))
}
