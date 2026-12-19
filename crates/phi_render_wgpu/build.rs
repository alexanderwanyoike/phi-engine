use std::{error::Error, fs, path::Path};
use wesl::syntax::{ModulePath, PathOrigin};

fn main() -> Result<(), Box<dyn Error>> {
    let shaders = Path::new("src/shaders");
    let output = std::env::var("OUT_DIR")?;
    println!("cargo:rerun-if-changed={}", shaders.display());

    for (level, full) in [("full", true), ("standard", false)] {
        for shader in [
            "bloom",
            "debug_lines",
            "fxaa",
            "pbr3d",
            "shadow_depth",
            "particle",
            "particle_2d",
            "postprocess",
            "sky",
            "sky3d",
            "sky_cube_filter",
            "sprite2d",
            "sprite_image",
            "ui_shapes",
            "ui_image",
            // Test fixtures for the exact sky test. The engine does not use them.
            "old_sky3d",
            "old_sky_light",
        ]
        .into_iter()
        .chain((!full).then_some("background2d"))
        .chain(full.then_some("hdr_scene_probe"))
        .chain(full.then_some("material_vertex_probe"))
        .chain(full.then_some("ao_prepass"))
        .chain(full.then_some("ao_depth"))
        .chain(full.then_some("ao_visibility"))
        .chain(full.then_some("ao_denoise"))
        {
            for skinned in [false].into_iter().chain(
                matches!(
                    shader,
                    "pbr3d" | "shadow_depth" | "ao_prepass" | "material_vertex_probe"
                )
                .then_some(true),
            ) {
                let components = match shader {
                    "pbr3d" => vec!["material", "forward"],
                    "shadow_depth" | "ao_prepass" => vec!["material", "depth"],
                    "sky" => vec!["material", "sky"],
                    "old_sky3d" | "old_sky_light" => vec!["test_fixtures", shader],
                    _ => vec![shader],
                };
                let source = ModulePath::new(
                    PathOrigin::Absolute,
                    components.into_iter().map(str::to_owned).collect(),
                );
                let suffix = if skinned { "-skinned" } else { "" };
                let name = format!("{shader}-{level}{suffix}.wgsl");
                let mut compiler = wesl::Compiler::default();
                compiler.options.features.set("full_level", full);
                compiler.options.features.set("skinned", skinned);
                compiler
                    .options
                    .features
                    .set("shadow_depth", shader == "shadow_depth");
                let wgsl = compiler
                    .compile_module(shaders, &source)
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
                if shader == "pbr3d" {
                    let textures = module
                        .global_variables
                        .iter()
                        .filter(|(_, global)| {
                            matches!(
                                module.types[global.ty].inner,
                                naga::TypeInner::Image {
                                    class: naga::ImageClass::Sampled { .. }
                                        | naga::ImageClass::Depth { .. },
                                    ..
                                }
                            )
                        })
                        .count();
                    if textures > 7 {
                        return Err(format!(
                            "{name} has {textures} sampled textures; expected at most 7"
                        )
                        .into());
                    }
                }
                let path = Path::new(&output).join(name);
                fs::write(&path, wgsl).map_err(|error| format!("{}: {error}", path.display()))?;
            }
        }
    }
    Ok(())
}
