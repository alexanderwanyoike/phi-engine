//! Build-time composition with both composers. The engine HLDD wants engine shaders composed here.
#[path = "src/oil.rs"]
mod oil;
#[path = "src/wesl_composer.rs"]
mod wesl_composer;

use std::{fmt::Write as _, fs, path::Path, time::Instant};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = std::env::var("OUT_DIR").expect("OUT_DIR");
    let oil_dir = root.join("shaders/naga_oil");
    let wesl_dir = root.join("shaders/wesl");
    println!("cargo:rerun-if-changed=shaders");

    let lighting_text = fs::read_to_string(oil_dir.join("lighting.wgsl")).expect("read");
    let pbr_text = fs::read_to_string(oil_dir.join("pbr3d.wgsl")).expect("read");
    let lighting = oil::Source { path: "shaders/naga_oil/lighting.wgsl", text: &lighting_text };
    let pbr = oil::Source { path: "shaders/naga_oil/pbr3d.wgsl", text: &pbr_text };

    let mut code = String::new();
    let mut timing = String::new();
    for (name, full) in [("STANDARD", false), ("FULL", true)] {
        let start = Instant::now();
        let oil_wgsl = oil::compose_wgsl(&lighting, &pbr, full)
            .unwrap_or_else(|e| panic!("naga_oil {name}:\n{e}"));
        let oil_us = start.elapsed().as_micros();
        let start = Instant::now();
        let wesl_wgsl = wesl_composer::compose_dir(&wesl_dir, full)
            .unwrap_or_else(|e| panic!("wesl {name}:\n{e}"))
            .to_string();
        // WESL does not validate with naga, so the build script must do it to give the same check.
        let module = naga::front::wgsl::parse_str(&wesl_wgsl).expect("naga parses the WESL output");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .expect("naga validates the WESL output");
        let wesl_us = start.elapsed().as_micros();
        writeln!(code, "pub const OIL_{name}: &str = {oil_wgsl:?};").unwrap();
        writeln!(code, "pub const WESL_{name}: &str = {wesl_wgsl:?};").unwrap();
        writeln!(timing, "{name} naga_oil (compose, validate, write WGSL) {oil_us} us, wesl (compose, naga parse, validate) {wesl_us} us").unwrap();
    }
    fs::write(Path::new(&out).join("built.rs"), code).expect("write");
    fs::write(Path::new(&out).join("build_timing.txt"), timing).expect("write");
}
