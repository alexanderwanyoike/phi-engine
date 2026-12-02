use std::collections::BTreeMap;

use js_sys::Object;
use wasm_bindgen::prelude::*;

use crate::error_kind::ErrorKind;
use crate::game_error::GameError;

#[wasm_bindgen]
extern "C" {
    /// The project files that the page fetched: `phi.toml`, and the scenes by project path.
    #[wasm_bindgen(typescript_type = "GameFiles")]
    pub type GameFiles;

    #[wasm_bindgen(method, getter)]
    fn manifest(this: &GameFiles) -> Option<String>;

    #[wasm_bindgen(method, getter)]
    fn scenes(this: &GameFiles) -> JsValue;
}

/// The text of `phi.toml`, and the text of each scene by project path.
pub(crate) fn read_game_files(
    files: &GameFiles,
) -> Result<(String, BTreeMap<String, String>), GameError> {
    let manifest = files
        .manifest()
        .ok_or_else(|| GameError::missing_file("phi.toml"))?;
    let scenes = files.scenes();
    // No scenes is a project without its entry scene, and that gives a missing-file error.
    if scenes.is_undefined() || scenes.is_null() {
        return Ok((manifest, BTreeMap::new()));
    }
    if !scenes.is_object() {
        return Err(GameError::new(
            ErrorKind::Engine,
            "the scenes of the game files must be an object of scene text by path",
        ));
    }
    let scenes = Object::entries(scenes.unchecked_ref())
        .iter()
        .map(|entry| {
            let entry: js_sys::Array = entry.unchecked_into();
            let path = entry.get(0).as_string().unwrap_or_default();
            let text = entry.get(1).as_string().ok_or_else(|| {
                GameError::new(ErrorKind::Engine, format!("the scene {path} is not text"))
            })?;
            Ok((path, text))
        })
        .collect::<Result<_, GameError>>()?;
    Ok((manifest, scenes))
}
