use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::output_folder::OutputFolder;
use super::toolchain::Toolchain;
use super::web_build_error::WebBuildError;

const ENGINE_CRATE: &str = "phi_web";
const WASM_TARGET: &str = "wasm32-unknown-unknown";
/// The Cargo profile in the root Cargo.toml for the engine of a web build.
const WEB_PROFILE: &str = "web-release";
/// The name that wasm-bindgen gives the engine file.
const ENGINE_FILE: &str = "phi_web_bg.wasm";

/// The Phi Engine repository that this phi was built from. Until Phi has prebuilt engine
/// files, the web build compiles them from this source, so that they match this phi.
pub struct EngineSource {
    root: PathBuf,
}

impl EngineSource {
    pub fn of_this_phi() -> Result<Self, WebBuildError> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        if root
            .join("crates")
            .join(ENGINE_CRATE)
            .join("Cargo.toml")
            .is_file()
        {
            Ok(Self { root })
        } else {
            Err(WebBuildError::NoEngineSource { root })
        }
    }

    /// The version of the wasm-bindgen crate in `Cargo.lock`.
    pub fn wasm_bindgen_version(&self) -> Result<String, WebBuildError> {
        let path = self.root.join("Cargo.lock");
        let text = std::fs::read_to_string(&path).map_err(WebBuildError::io(&path))?;
        let invalid = |reason: String| WebBuildError::NoWasmBindgenVersion {
            path: path.clone(),
            reason,
        };
        let lock: toml::Table = toml::from_str(&text).map_err(|err| invalid(err.to_string()))?;
        lock.get("package")
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
            .find(|package| {
                package.get("name").and_then(toml::Value::as_str) == Some("wasm-bindgen")
            })
            .and_then(|package| package.get("version"))
            .and_then(toml::Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| invalid("it has no wasm-bindgen package".to_owned()))
    }

    /// Compiles the engine for the web, and writes its files and bindings to the folder.
    pub fn build(&self, tools: &Toolchain, out: &OutputFolder) -> Result<(), WebBuildError> {
        let wasm = self.compile(tools)?;
        tools.wasm_bindgen.run([
            OsStr::new("--target"),
            OsStr::new("web"),
            OsStr::new("--no-typescript"),
            OsStr::new("--out-dir"),
            out.root().as_os_str(),
            wasm.as_os_str(),
        ])?;
        let engine_file = out.root().join(ENGINE_FILE);
        tools.wasm_opt.run([
            OsStr::new("-Oz"),
            engine_file.as_os_str(),
            OsStr::new("-o"),
            engine_file.as_os_str(),
        ])?;
        Ok(())
    }

    /// Runs cargo, and finds the .wasm file in its messages, because only cargo knows its
    /// target folder. Cargo runs in the source folder, so that the toolchain and
    /// cargo settings of the game folder do not change the engine.
    fn compile(&self, tools: &Toolchain) -> Result<PathBuf, WebBuildError> {
        let messages = tools.cargo.run_in(
            &self.root,
            [
                OsStr::new("build"),
                OsStr::new("--locked"),
                OsStr::new("--profile"),
                OsStr::new(WEB_PROFILE),
                OsStr::new("--target"),
                OsStr::new(WASM_TARGET),
                OsStr::new("-p"),
                OsStr::new(ENGINE_CRATE),
                OsStr::new("--message-format=json-render-diagnostics"),
            ],
        )?;
        for line in String::from_utf8_lossy(&messages).lines() {
            let message: Value = serde_json::from_str(line).map_err(WebBuildError::CargoMessage)?;
            if message["reason"] != "compiler-artifact" || message["target"]["name"] != ENGINE_CRATE
            {
                continue;
            }
            let wasm = message["filenames"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .find(|file| file.ends_with(".wasm"));
            if let Some(wasm) = wasm {
                return Ok(PathBuf::from(wasm));
            }
        }
        Err(WebBuildError::NoEngineFile)
    }
}
