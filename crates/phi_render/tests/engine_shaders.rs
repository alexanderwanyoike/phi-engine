use std::{fs, path::Path};

use wgpu::naga;

#[test]
fn engine_shader_variants_are_valid_wgsl() {
    let output = option_env!("OUT_DIR").expect("engine shaders are composed at build time");
    for shader in [
        "bloom",
        "grid",
        "pbr3d",
        "postprocess",
        "sky3d",
        "sprite2d",
        "ui_shapes",
    ] {
        for level in ["full", "standard"] {
            let path = Path::new(output).join(format!("{shader}-{level}.wgsl"));
            let source = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            let module = naga::front::wgsl::parse_str(&source)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&module)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        }
    }
}
