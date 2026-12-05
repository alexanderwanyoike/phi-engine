use std::{error::Error, fs, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let shaders = Path::new("src/shaders");
    let output = std::env::var("OUT_DIR")?;
    println!("cargo:rerun-if-changed={}", shaders.display());

    for shader in [
        "bloom",
        "grid",
        "pbr3d",
        "postprocess",
        "sky3d",
        "sprite2d",
        "ui_shapes",
    ] {
        let source = shaders.join(format!("{shader}.wesl"));
        for (level, full) in [("full", true), ("standard", false)] {
            let name = format!("{shader}-{level}.wgsl");
            let mut compiler = wesl::Compiler::default();
            compiler.options.features.set("full_level", full);
            let wgsl = compiler
                .compile(&source)
                .map_err(|error| format!("{name}: {error}"))?
                .to_string();
            let module = naga::front::wgsl::parse_str(&wgsl)
                .map_err(|error| error.emit_to_string_with_path(&wgsl, &name))?;
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&module)
            .map_err(|error| error.emit_to_string_with_path(&wgsl, &name))?;
            let path = Path::new(&output).join(name);
            fs::write(&path, wgsl).map_err(|error| format!("{}: {error}", path.display()))?;
        }
    }
    Ok(())
}
