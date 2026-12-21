use std::path::PathBuf;
use std::process::ExitStatus;

use phi_engine::script::ScriptError;
use phi_engine::ProjectError;
use thiserror::Error;

use crate::names_file_error::NamesFileError;

#[derive(Debug, Error)]
pub enum WebBuildError {
    #[error("could not write the shader index: {0}")]
    ShaderIndex(#[source] serde_json::Error),
    #[error(transparent)]
    Shader(#[from] phi_engine::render::ShaderError),
    #[error(transparent)]
    Asset(#[from] phi_engine::asset::AssetError),
    #[error(transparent)]
    AssetPath(#[from] phi_engine::asset::AssetPathError),
    #[error("{0}")]
    Project(#[from] ProjectError),
    #[error(transparent)]
    NamesFile(#[from] NamesFileError),
    #[error("{0}")]
    Script(#[from] ScriptError),
    #[error("remove max_gzip_kb from the [web] table of phi.toml. Web builds have no size limit")]
    RemovedSizeLimit,
    #[error(
        "{} has no phi-engine package in node_modules. Run `yarn install` in the project folder",
        .0.display()
    )]
    MissingSdkPackage(PathBuf),
    #[error(
        "the project has no {}. The loader page shows this picture before Play. Make a picture with `phi run <project> --screenshot screenshot.png --frames <n>`, and save it as WebP, for example with `cwebp -q 80 screenshot.png -o screenshot.webp`",
        .0.display()
    )]
    NoScreenshot(PathBuf),
    #[error("the web build needs {tool}, and it is not on PATH. {install}")]
    MissingTool { tool: &'static str, install: String },
    #[error("the web build needs the wasm-bindgen of the engine, but PATH has {found}. {install}")]
    WrongWasmBindgen { found: String, install: String },
    #[error("could not start {tool}: {source}")]
    ToolStart {
        tool: &'static str,
        #[source]
        source: std::io::Error,
    },
    #[error("{tool} failed ({status})")]
    ToolFailed {
        tool: &'static str,
        status: ExitStatus,
    },
    #[error(
        "phi compiles the engine from the Phi Engine source, but {} has no crates/phi_web. For phi build --web, use a release phi. Else use a phi that you built from the repository",
        root.display()
    )]
    NoEngineSource { root: PathBuf },
    #[error("{} gives no wasm-bindgen version: {reason}", path.display())]
    NoWasmBindgenVersion { path: PathBuf, reason: String },
    #[error("could not read the target directory from cargo metadata: {0}")]
    CargoMetadata(#[source] serde_json::Error),
    #[error("cargo gave a message that is not JSON: {0}")]
    CargoMessage(#[source] serde_json::Error),
    #[error("cargo made no phi_web .wasm file")]
    NoEngineFile,
    #[error(
        "{} is not empty and has no files.json of a web build. Choose an empty folder",
        .0.display()
    )]
    OutNotEmpty(PathBuf),
    #[error("the name of {} is not UTF-8, so files.json cannot list it", .0.display())]
    NameNotUtf8(PathBuf),
    #[error("{} is not a path in the output folder", .0.display())]
    PathOutsideOutput(PathBuf),
    #[error("the web build writes {0} two times. Each output file needs its own path.")]
    SameOutputPath(String),
    #[error("could not use {}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

impl WebBuildError {
    /// Gives a closure for `map_err` that adds the path to an I/O error.
    pub fn io(path: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.into();
        move |source| Self::Io { path, source }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phi_without_engine_files_or_source_says_to_use_a_release_phi() {
        let message = WebBuildError::NoEngineSource {
            root: PathBuf::from("/moved"),
        }
        .to_string();
        assert!(
            message.contains("phi compiles the engine")
                && message.contains("For phi build --web, use a release phi")
                && message.contains("repository"),
            "no clear error: {message}"
        );
    }
}
