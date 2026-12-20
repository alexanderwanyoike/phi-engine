use std::collections::{BTreeMap, BTreeSet};

use js_sys::{Object, Uint8Array};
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

    #[wasm_bindgen(method, getter)]
    fn fonts(this: &GameFiles) -> JsValue;

    #[wasm_bindgen(method, getter)]
    fn assets(this: &GameFiles) -> JsValue;
}

pub(crate) struct GameText {
    pub(crate) manifest: String,
    pub(crate) scenes: BTreeMap<String, String>,
    pub(crate) prefabs: BTreeMap<String, String>,
    pub(crate) fonts: BTreeMap<String, Vec<u8>>,
    pub(crate) assets: BTreeSet<String>,
}

pub(crate) fn read_game_files(files: &GameFiles) -> Result<GameText, GameError> {
    let manifest = files
        .manifest()
        .ok_or_else(|| GameError::missing_file("phi.toml"))?;
    Ok(GameText {
        manifest,
        scenes: read_text_files(files.scenes(), "scene")?,
        prefabs: read_text_files(files.prefabs(), "prefab")?,
        fonts: read_font_files(files.fonts())?,
        assets: read_asset_paths(files.assets())?,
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

fn read_font_files(files: JsValue) -> Result<BTreeMap<String, Vec<u8>>, GameError> {
    if files.is_undefined() || files.is_null() {
        return Ok(BTreeMap::new());
    }
    if !files.is_object() || js_sys::Array::is_array(&files) {
        return Err(GameError::new(
            ErrorKind::Engine,
            "the fonts of the game files must be an object of font bytes by path",
        ));
    }
    Object::entries(files.unchecked_ref())
        .iter()
        .map(|entry| {
            let entry: js_sys::Array = entry.unchecked_into();
            let path = entry.get(0).as_string().unwrap_or_default();
            let bytes = entry.get(1).dyn_into::<Uint8Array>().map_err(|_| {
                GameError::new(
                    ErrorKind::Engine,
                    format!("the font {path} is not a Uint8Array"),
                )
            })?;
            Ok((path, bytes.to_vec()))
        })
        .collect()
}

fn read_asset_paths(value: JsValue) -> Result<BTreeSet<String>, GameError> {
    if value.is_undefined() || value.is_null() {
        return Ok(BTreeSet::new());
    }
    if !js_sys::Array::is_array(&value) {
        return Err(GameError::new(
            ErrorKind::Engine,
            "the assets of the game files must be an array of paths",
        ));
    }
    let paths: js_sys::Array = value.unchecked_into();
    paths
        .iter()
        .map(|path| {
            path.as_string()
                .ok_or_else(|| GameError::new(ErrorKind::Engine, "an asset path is not text"))
        })
        .collect()
}
