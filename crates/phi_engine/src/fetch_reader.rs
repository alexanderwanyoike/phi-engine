use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use js_sys::{encode_uri_component, Uint8Array};
use phi_asset::{AssetPath, FileReader, ReadError, ReadResult};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::Response;

/// Reads only project files listed by the web build, and only on request.
pub struct FetchReader {
    paths: Rc<BTreeSet<String>>,
    results: Rc<RefCell<Vec<ReadResult>>>,
}

impl FetchReader {
    pub fn new(paths: BTreeSet<String>) -> Self {
        Self {
            paths: Rc::new(paths),
            results: Rc::new(RefCell::new(Vec::new())),
        }
    }

    #[cfg(feature = "test_hooks")]
    pub async fn read_for_test(mut self, path: &AssetPath) -> Result<Vec<u8>, ReadError> {
        self.start(path);
        loop {
            if let Some((_, result)) = self.poll().pop() {
                return result;
            }
            crate::web_asset_wait::wait_for_browser_frame()
                .await
                .map_err(|error| ReadError::Io(error.to_string()))?;
        }
    }
}

impl FileReader for FetchReader {
    fn start(&mut self, path: &AssetPath) {
        let path = path.clone();
        let paths = self.paths.clone();
        let results = self.results.clone();
        spawn_local(async move {
            let result = read_asset(&paths, &path).await;
            results.borrow_mut().push((path, result));
        });
    }

    fn poll(&mut self) -> Vec<ReadResult> {
        std::mem::take(&mut *self.results.borrow_mut())
    }
}

async fn read_asset(paths: &BTreeSet<String>, path: &AssetPath) -> Result<Vec<u8>, ReadError> {
    let file = path.file().as_str();
    if !paths.contains(file) {
        return Err(ReadError::Missing);
    }
    if path.kind() == Ok(phi_asset::AssetKind::Shader) {
        #[cfg(feature = "basic")]
        return Ok(b"{}".to_vec());
        #[cfg(not(feature = "basic"))]
        return read_shaders(paths, file).await;
    }
    fetch(file).await
}

#[cfg(not(feature = "basic"))]
async fn read_shaders(paths: &BTreeSet<String>, file: &str) -> Result<Vec<u8>, ReadError> {
    let level = if cfg!(feature = "webgpu") {
        phi_render::RenderLevel::Full
    } else {
        phi_render::RenderLevel::Standard
    };
    let metadata = crate::web_shader::index_path(file, level);
    if !paths.contains(&metadata) {
        return Err(ReadError::Missing);
    }
    let data = fetch(&metadata).await?;
    let mut uses: std::collections::BTreeMap<String, serde_json::Map<String, serde_json::Value>> =
        phi_scene::parse_json_file(&data)
            .map_err(|cause| ReadError::Io(format!("{metadata}: {cause}")))?;
    for (usage, symbols) in &mut uses {
        let path = crate::web_shader::source_path(file, usage, level);
        if !paths.contains(&path) {
            return Err(ReadError::Missing);
        }
        let text = String::from_utf8(fetch(&path).await?)
            .map_err(|cause| ReadError::Io(format!("{path}: {cause}")))?;
        symbols.insert("wgsl".into(), text.into());
    }
    serde_json::to_vec(&uses).map_err(|cause| ReadError::Io(cause.to_string()))
}

async fn fetch(file: &str) -> Result<Vec<u8>, ReadError> {
    let encoded = file
        .split('/')
        .map(|part| String::from(encode_uri_component(part)))
        .collect::<Vec<_>>()
        .join("/");
    let url = format!("game/{encoded}");
    let window = web_sys::window().ok_or_else(|| ReadError::Io("no browser window".into()))?;
    let response: Response = JsFuture::from(window.fetch_with_str(&url))
        .await
        .map_err(js_error)?
        .dyn_into()
        .map_err(js_error)?;
    if response.status() == 404 {
        return Err(ReadError::Missing);
    }
    if !response.ok() {
        return Err(ReadError::Io(format!(
            "HTTP {} {}",
            response.status(),
            response.status_text()
        )));
    }
    let buffer = JsFuture::from(response.array_buffer().map_err(js_error)?)
        .await
        .map_err(js_error)?;
    Ok(Uint8Array::new(&buffer).to_vec())
}

fn js_error(error: JsValue) -> ReadError {
    ReadError::Io(format!("{error:?}"))
}
