use std::path::Path;

use phi_engine::render::{PBR_NEUTRAL_LICENSE, TONY_LUT_LICENSE};

use super::embedded_engine::EmbeddedEngine;
use super::engine_source::EngineSource;
use super::output_folder::OutputFolder;
use super::web_build_error::WebBuildError;

/// The engine file that wasm-bindgen writes.
pub const ENGINE_FILE: &str = "phi_web_bg.wasm";
/// The bindings file that wasm-bindgen writes.
pub const BINDINGS_FILE: &str = "phi_web.js";
pub const FULL_ENGINE_FILE: &str = "full/phi_web_bg.wasm";
pub const FULL_BINDINGS_FILE: &str = "full/phi_web.js";
pub const BASIC_ENGINE_FILE: &str = "basic/phi_web_bg.wasm";
pub const BASIC_BINDINGS_FILE: &str = "basic/phi_web.js";

/// Where the web build gets the engine files that match this phi.
pub enum EngineFiles {
    /// The files in this phi, from the `prebuilt-web-engine` feature.
    Embedded(EmbeddedEngine),
    /// The repository that this phi was built from. The build compiles the engine from it,
    /// so that a change to the engine source is in the next web build.
    Source(EngineSource),
}

impl EngineFiles {
    pub fn of_this_phi() -> Result<Self, WebBuildError> {
        match EmbeddedEngine::IN_THIS_PHI {
            Some(engine) => Ok(Self::Embedded(engine)),
            None => EngineSource::of_this_phi().map(Self::Source),
        }
    }

    /// Fails before the build starts if a tool for these engine files is missing.
    pub fn check_tools(&self) -> Result<(), WebBuildError> {
        match self {
            Self::Embedded(_) => Ok(()),
            Self::Source(source) => source.check_tools(),
        }
    }

    pub fn write(&self, out: &OutputFolder) -> Result<(), WebBuildError> {
        match self {
            Self::Embedded(engine) => engine.write(out),
            Self::Source(source) => source.build(out.root()),
        }?;
        for (name, text) in TONEMAP_LICENSES {
            out.write(&format!("licenses/{name}"), text)?;
        }
        Ok(())
    }
}

const TONEMAP_LICENSES: [(&str, &str); 2] = [
    ("pbr-neutral-Apache-2.0.txt", PBR_NEUTRAL_LICENSE),
    ("tony-mc-mapface-MIT.txt", TONY_LUT_LICENSE),
];

pub(super) fn write_tonemap_licenses(out: &Path) -> Result<(), WebBuildError> {
    let folder = out.join("licenses");
    std::fs::create_dir_all(&folder).map_err(WebBuildError::io(&folder))?;
    for (name, text) in TONEMAP_LICENSES {
        let file = folder.join(name);
        std::fs::write(&file, text).map_err(WebBuildError::io(file))?;
    }
    Ok(())
}
