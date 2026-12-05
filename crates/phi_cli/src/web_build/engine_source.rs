use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::engine_files::ENGINE_FILE;
use super::toolchain::Toolchain;
use super::web_backend::WebBackend;
use super::web_build_error::WebBuildError;

const ENGINE_CRATE: &str = "phi_web";
const WASM_TARGET: &str = "wasm32-unknown-unknown";
/// The Cargo profile in the root Cargo.toml for the engine of a web build.
const WEB_PROFILE: &str = "web-release";

/// The Phi Engine repository that this phi was built from, and the tools that compile the
/// engine from it.
pub struct EngineSource {
    root: PathBuf,
    tools: Toolchain,
}

impl EngineSource {
    pub fn of_this_phi() -> Result<Self, WebBuildError> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        if !root
            .join("crates")
            .join(ENGINE_CRATE)
            .join("Cargo.toml")
            .is_file()
        {
            return Err(WebBuildError::NoEngineSource { root });
        }
        let tools = Toolchain::new(&wasm_bindgen_version(&root)?);
        Ok(Self { root, tools })
    }

    /// Fails before the build starts if a tool is missing or has the wrong version.
    pub fn check_tools(&self) -> Result<(), WebBuildError> {
        self.tools.check()
    }

    /// Compiles the three engines and writes each build before compiling the next.
    pub fn build(&self, out: &Path) -> Result<(), WebBuildError> {
        let metadata = self.tools.cargo.run_in(
            &self.root,
            ["metadata", "--locked", "--format-version", "1", "--no-deps"],
        )?;
        let metadata: Value =
            serde_json::from_slice(&metadata).map_err(WebBuildError::CargoMetadata)?;
        let target = metadata
            .get("target_directory")
            .cloned()
            .unwrap_or_default();
        let target_root = serde_json::from_value::<PathBuf>(target)
            .map_err(WebBuildError::CargoMetadata)?
            .join("phi-web");
        for backend in WebBackend::ALL {
            let folder = out.join(backend.folder());
            std::fs::create_dir_all(&folder).map_err(WebBuildError::io(&folder))?;
            // Cargo releases its lock before wasm-bindgen reads the raw engine.
            let target = target_root.join(backend.feature());
            self.build_backend(&folder, &target, backend)?;
        }
        Ok(())
    }

    fn build_backend(
        &self,
        out: &Path,
        target: &Path,
        backend: WebBackend,
    ) -> Result<(), WebBuildError> {
        let wasm = self.compile(target, backend)?;
        self.tools.wasm_bindgen.run([
            OsStr::new("--target"),
            OsStr::new("web"),
            OsStr::new("--no-typescript"),
            OsStr::new("--out-dir"),
            out.as_os_str(),
            wasm.as_os_str(),
        ])?;
        let engine_file = out.join(ENGINE_FILE);
        self.tools.wasm_opt.run([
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
    fn compile(&self, target: &Path, backend: WebBackend) -> Result<PathBuf, WebBuildError> {
        let messages = self.tools.cargo.run_in(
            &self.root,
            [
                OsStr::new("build"),
                OsStr::new("--locked"),
                OsStr::new("--profile"),
                OsStr::new(WEB_PROFILE),
                OsStr::new("--target"),
                OsStr::new(WASM_TARGET),
                OsStr::new("--target-dir"),
                target.as_os_str(),
                OsStr::new("-p"),
                OsStr::new(ENGINE_CRATE),
                OsStr::new("--no-default-features"),
                OsStr::new("--features"),
                OsStr::new(backend.feature()),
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

/// The version of the wasm-bindgen crate in `Cargo.lock`.
fn wasm_bindgen_version(root: &Path) -> Result<String, WebBuildError> {
    let path = root.join("Cargo.lock");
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
        .find(|package| package.get("name").and_then(toml::Value::as_str) == Some("wasm-bindgen"))
        .and_then(|package| package.get("version"))
        .and_then(toml::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| invalid("it has no wasm-bindgen package".to_owned()))
}
