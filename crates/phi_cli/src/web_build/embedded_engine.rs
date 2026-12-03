use super::engine_files::{BINDINGS_FILE, ENGINE_FILE};
use super::output_folder::OutputFolder;
use super::web_build_error::WebBuildError;

/// The engine files in this phi.
#[derive(Clone, Copy)]
pub struct EmbeddedEngine {
    engine: &'static [u8],
    bindings: &'static [u8],
}

impl EmbeddedEngine {
    /// scripts/build-web-engine.sh writes the files to web-engine/ before the release
    /// workflow builds phi with the feature.
    #[cfg(feature = "prebuilt-web-engine")]
    pub const IN_THIS_PHI: Option<Self> = Some(Self {
        engine: include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/web-engine/phi_web_bg.wasm"
        )),
        bindings: include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/web-engine/phi_web.js"
        )),
    });
    #[cfg(not(feature = "prebuilt-web-engine"))]
    pub const IN_THIS_PHI: Option<Self> = None;

    pub fn write(&self, out: &OutputFolder) -> Result<(), WebBuildError> {
        out.write(ENGINE_FILE, self.engine)?;
        out.write(BINDINGS_FILE, self.bindings)
    }
}
