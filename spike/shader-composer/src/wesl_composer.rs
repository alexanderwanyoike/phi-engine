//! Composition with WESL (wesl-rs). The build script and the run-time path share this file.
use std::path::Path;

use wesl::{resolver::VirtualResolver, syntax::ModulePath, Compiler};

fn main_path() -> ModulePath {
    "package::pbr3d".parse().expect("valid module path")
}

/// Run-time path: the sources come from memory, as a game shader would.
pub fn compose_virtual(lighting: &str, pbr: &str, full: bool) -> Result<String, String> {
    let mut resolver = VirtualResolver::new();
    resolver.add_module("package::lighting".parse().expect("path"), lighting.into());
    resolver.add_module(main_path(), pbr.into());
    let mut compiler = Compiler::default().with_resolver(resolver);
    compiler.options.features.set("full_level", full);
    compiler
        .compile_module(&main_path())
        .map(|r| r.to_string())
        .map_err(|e| e.to_string())
}

/// Build-time path: the sources come from files, with file names in the errors.
pub fn compose_dir(dir: &Path, full: bool) -> Result<wesl::CompileResult, String> {
    let mut compiler = Compiler::default();
    compiler.options.features.set("full_level", full);
    compiler.compile(dir.join("pbr3d.wesl")).map_err(|e| e.to_string())
}
