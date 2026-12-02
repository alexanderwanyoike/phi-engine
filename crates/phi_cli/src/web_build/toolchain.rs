use super::tool::Tool;
use super::web_build_error::WebBuildError;

/// The programs that the web build runs.
pub struct Toolchain {
    /// `bundle_script` runs Bun, so the web build only checks it.
    bun: Tool,
    pub cargo: Tool,
    pub wasm_bindgen: Tool,
    pub wasm_opt: Tool,
    /// The version of the wasm-bindgen crate that the engine uses.
    wasm_bindgen_version: String,
}

impl Toolchain {
    pub fn new(wasm_bindgen_version: &str) -> Self {
        Self {
            bun: Tool {
                name: "bun",
                install: "Install Bun from https://bun.sh/docs/installation".to_owned(),
            },
            cargo: Tool {
                name: "cargo",
                install: "Install Rust from https://www.rust-lang.org/tools/install".to_owned(),
            },
            wasm_bindgen: Tool {
                name: "wasm-bindgen",
                install: wasm_bindgen_install(wasm_bindgen_version),
            },
            wasm_opt: Tool {
                name: "wasm-opt",
                install: "Install binaryen from https://github.com/WebAssembly/binaryen/releases and put its bin folder on PATH".to_owned(),
            },
            wasm_bindgen_version: wasm_bindgen_version.to_owned(),
        }
    }

    /// Fails before the build starts if a tool is missing or has the wrong version.
    pub fn check(&self) -> Result<(), WebBuildError> {
        self.bun.run(["--version"])?;
        self.wasm_opt.run(["--version"])?;
        // wasm-bindgen writes the bindings for the crate, so the versions must be equal.
        let output = self.wasm_bindgen.run(["--version"])?;
        let found = String::from_utf8_lossy(&output).trim().to_owned();
        if found != format!("wasm-bindgen {}", self.wasm_bindgen_version) {
            return Err(WebBuildError::WrongWasmBindgen {
                found,
                install: wasm_bindgen_install(&self.wasm_bindgen_version),
            });
        }
        Ok(())
    }
}

fn wasm_bindgen_install(version: &str) -> String {
    format!("Install it with: cargo install wasm-bindgen-cli --version {version} --locked")
}
