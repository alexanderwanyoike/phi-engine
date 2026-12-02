use super::tool::Tool;

/// The programs that the web build runs.
pub struct Toolchain {
    pub cargo: Tool,
    pub wasm_bindgen: Tool,
    pub wasm_opt: Tool,
}

impl Toolchain {
    /// `wasm_bindgen_version` is the version of the wasm-bindgen crate that the engine uses.
    pub fn new(wasm_bindgen_version: &str) -> Self {
        Self {
            cargo: Tool {
                name: "cargo",
                install: "Install Rust from https://www.rust-lang.org/tools/install".to_owned(),
            },
            wasm_bindgen: Tool {
                name: "wasm-bindgen",
                install: format!(
                    "Install it with: cargo install wasm-bindgen-cli --version {wasm_bindgen_version} --locked"
                ),
            },
            wasm_opt: Tool {
                name: "wasm-opt",
                install: "Install binaryen from https://github.com/WebAssembly/binaryen/releases and put its bin folder on PATH".to_owned(),
            },
        }
    }
}
