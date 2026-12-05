use super::engine_files::{
    BASIC_BINDINGS_FILE, BASIC_ENGINE_FILE, BINDINGS_FILE, ENGINE_FILE, FULL_BINDINGS_FILE,
    FULL_ENGINE_FILE,
};
use super::output_folder::OutputFolder;
use super::web_build_error::WebBuildError;

/// The engine files in this phi.
pub struct EmbeddedEngine {
    engine: &'static [u8],
    bindings: &'static [u8],
    full_engine: &'static [u8],
    full_bindings: &'static [u8],
    basic_engine: &'static [u8],
    basic_bindings: &'static [u8],
}

impl EmbeddedEngine {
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
        full_engine: include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/web-engine/full/phi_web_bg.wasm"
        )),
        full_bindings: include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/web-engine/full/phi_web.js"
        )),
        basic_engine: include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/web-engine/basic/phi_web_bg.wasm"
        )),
        basic_bindings: include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/web-engine/basic/phi_web.js"
        )),
    });
    #[cfg(not(feature = "prebuilt-web-engine"))]
    pub const IN_THIS_PHI: Option<Self> = None;

    pub fn write(&self, out: &OutputFolder) -> Result<(), WebBuildError> {
        out.write(ENGINE_FILE, self.engine)?;
        out.write(BINDINGS_FILE, self.bindings)?;
        out.write(FULL_ENGINE_FILE, self.full_engine)?;
        out.write(FULL_BINDINGS_FILE, self.full_bindings)?;
        out.write(BASIC_ENGINE_FILE, self.basic_engine)?;
        out.write(BASIC_BINDINGS_FILE, self.basic_bindings)
    }
}
