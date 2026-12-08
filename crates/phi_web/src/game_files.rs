use std::collections::BTreeMap;

use js_sys::Object;
use wasm_bindgen::prelude::*;

use crate::error_kind::ErrorKind;
use crate::game_error::GameError;

#[wasm_bindgen]
extern "C" {
    /// The project files that the page fetched, by project path.
    #[wasm_bindgen(typescript_type = "GameFiles")]
    pub type GameFiles;

    #[wasm_bindgen(method, getter)]
    fn manifest(this: &GameFiles) -> Option<String>;

    #[wasm_bindgen(method, getter)]
    fn scenes(this: &GameFiles) -> JsValue;

    #[wasm_bindgen(method, getter)]
    fn prefabs(this: &GameFiles) -> JsValue;
}

pub(crate) struct GameText {
    pub(crate) manifest: String,
    pub(crate) scenes: BTreeMap<String, String>,
    pub(crate) prefabs: BTreeMap<String, String>,
}

pub(crate) fn read_game_files(files: &GameFiles) -> Result<GameText, GameError> {
    let manifest = files
        .manifest()
        .ok_or_else(|| GameError::missing_file("phi.toml"))?;
    Ok(GameText {
        manifest,
        scenes: read_text_files(files.scenes(), "scene")?,
        prefabs: read_text_files(files.prefabs(), "prefab")?,
    })
}

fn read_text_files(files: JsValue, kind: &str) -> Result<BTreeMap<String, String>, GameError> {
    if files.is_undefined() || files.is_null() {
        return Ok(BTreeMap::new());
    }
    if !files.is_object() || js_sys::Array::is_array(&files) {
        return Err(GameError::new(
            ErrorKind::Engine,
            format!("the {kind}s of the game files must be an object of {kind} text by path"),
        ));
    }
    Object::entries(files.unchecked_ref())
        .iter()
        .map(|entry| {
            let entry: js_sys::Array = entry.unchecked_into();
            let path = entry.get(0).as_string().unwrap_or_default();
            let text = entry.get(1).as_string().ok_or_else(|| {
                GameError::new(ErrorKind::Engine, format!("the {kind} {path} is not text"))
            })?;
            Ok((path, text))
        })
        .collect()
}
