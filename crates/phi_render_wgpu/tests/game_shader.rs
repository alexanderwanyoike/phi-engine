#![cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]

use phi_asset::AssetPath;
use phi_render::RenderLevel;
use phi_render_wgpu::game_shader::{compose_game_shader, DepthPass, ShaderUse};
use phi_scene::GameShaderSource;

const SHADER: &str = "assets/shaders/stone.wesl";
const SURFACE: &str = r#"
import phi::material::hooks::{Surface, SurfaceInput};

fn surface(input: SurfaceInput) -> Surface {
    var s = input.surface;
    s.albedo = vec4<f32>(0.125, 0.625, 0.375, 1.0);
    return s;
}
"#;
const LIGHT: &str = r#"
import phi::material::hooks::{LightInput as Light, LightOutput as Output};

fn light(input: Light) -> Output {
    return Output(input.light_color * input.attenuation * input.shadow, vec3<f32>(0.0));
}
"#;

fn shader(source: &str) -> GameShaderSource {
    GameShaderSource::from_bytes(&AssetPath::new(SHADER).unwrap(), source.as_bytes()).unwrap()
}

#[test]
fn a_surface_hook_composes_for_both_gpu_levels_and_mesh_layouts() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        for skinned in [false, true] {
            let composed =
                compose_game_shader(&shader(SURFACE), ShaderUse::Forward { skinned }, level)
                    .unwrap();
            assert!(!composed.wgsl().is_empty());
        }
    }
}

#[test]
fn a_shader_without_a_surface_hook_uses_the_default() {
    let composed = compose_game_shader(
        &shader("// Use the default material hooks."),
        ShaderUse::Forward { skinned: false },
        RenderLevel::Standard,
    )
    .unwrap();
    assert!(!composed.wgsl().is_empty());
}

#[test]
fn a_light_hook_composes_with_either_surface_on_both_levels_and_mesh_layouts() {
    let combined = format!(
        "import phi::material::hooks::{{Surface, SurfaceInput}};\n{LIGHT}\n\
         fn surface(input: SurfaceInput) -> Surface {{ return input.surface; }}"
    );
    for source in [LIGHT, &combined] {
        let source = shader(source);
        for level in [RenderLevel::Full, RenderLevel::Standard] {
            for skinned in [false, true] {
                compose_game_shader(&source, ShaderUse::Forward { skinned }, level).unwrap();
            }
        }
    }
}

#[test]
fn a_wrong_light_signature_names_the_active_function() {
    for signature in [
        "fn light() {}",
        "fn light(input: f32) -> f32 { return input; }",
    ] {
        let source = shader(&format!(
            "import phi::material::hooks::{{LightInput, LightOutput}};\n\
             @if(full_level)\n\
             fn light(i: LightInput) -> LightOutput {{ return LightOutput(i.light_color, vec3<f32>(0.0)); }}\n\
             @else // fn light\n\
             {signature}"
        ));
        let error = compose_game_shader(
            &source,
            ShaderUse::Forward { skinned: false },
            RenderLevel::Standard,
        )
        .unwrap_err();
        assert_eq!(error.file.to_string(), SHADER, "{error}");
        assert_eq!(error.function.as_deref(), Some("light"), "{error}");
        assert_eq!(error.line.map(|line| line.get()), Some(5), "{error}");
        assert_eq!(
            error.message, "fn light must be fn light(in: LightInput) -> LightOutput",
            "{error}"
        );
    }
}

#[test]
fn a_shader_syntax_error_gives_the_game_file_and_line() {
    let error = compose_game_shader(
        &shader("// A comment.\nfn surface( {"),
        ShaderUse::Forward { skinned: false },
        RenderLevel::Full,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains(&format!("{SHADER}:2:")), "{error}");
}

#[test]
fn a_surface_hook_with_the_wrong_signature_has_a_clear_error() {
    let error = compose_game_shader(
        &shader("fn surface(x: f32) -> f32 { return x; }"),
        ShaderUse::Forward { skinned: false },
        RenderLevel::Standard,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains(SHADER), "{error}");
    assert!(
        error.contains("fn surface") && error.contains("SurfaceInput") && error.contains("Surface"),
        "{error}"
    );
}

#[test]
fn a_type_error_in_a_helper_gives_the_original_function() {
    let source = r#"import phi::material::hooks::{Surface, SurfaceInput};

fn paint(c: vec4<f32>) -> vec4<f32> {
    return c + vec3<f32>(1.0);
}

fn surface(s: SurfaceInput) -> Surface {
    var out = s.surface;
    out.albedo = paint(out.albedo);
    return out;
}
"#;
    let error = compose_game_shader(
        &shader(source),
        ShaderUse::Forward { skinned: false },
        RenderLevel::Full,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains(SHADER), "{error}");
    assert!(
        error.contains("fn paint") && error.contains("line 3"),
        "{error}"
    );
}

#[test]
fn a_surface_hook_disabled_for_one_level_uses_the_default_on_that_level() {
    let source = shader(
        r#"
import phi::material::hooks::{Surface, SurfaceInput};
@if(full_level)
fn surface(s: SurfaceInput) -> Surface {
    return s.surface;
}
"#,
    );
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        compose_game_shader(&source, ShaderUse::Forward { skinned: false }, level).unwrap();
    }
}

#[test]
fn a_surface_hook_can_use_import_aliases_for_its_types() {
    let source = shader(
        r#"
import phi::material::hooks::{Surface as Output, SurfaceInput as Input};
fn surface(s: Input) -> Output {
    return s.surface;
}
"#,
    );
    compose_game_shader(
        &source,
        ShaderUse::Forward { skinned: false },
        RenderLevel::Standard,
    )
    .unwrap();
}

#[test]
fn an_error_names_the_active_declaration_when_a_hook_depends_on_the_level() {
    for (standard_hook, expected) in [
        ("fn surface() {}", "fn surface must be fn surface"),
        (
            "fn surface(s: SurfaceInput) -> Surface { return s.uv; }",
            "line 5",
        ),
    ] {
        let source = shader(&format!(
            "import phi::material::hooks::{{Surface, SurfaceInput}};\n@if(full_level)\nfn surface(s: SurfaceInput) -> Surface {{ return s.surface; }}\n@else // fn surface\n{standard_hook}"
        ));
        let error = compose_game_shader(
            &source,
            ShaderUse::Forward { skinned: false },
            RenderLevel::Standard,
        )
        .unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
        assert_eq!(error.line.map(|line| line.get()), Some(5), "{error}");
    }
}

#[test]
fn an_invalid_shader_constant_gives_its_source_line() {
    let error = compose_game_shader(
        &shader(
            r#"import phi::material::hooks::{Surface, SurfaceInput};
const shade = missing;
fn surface(s: SurfaceInput) -> Surface {
    var out = s.surface;
    out.albedo = vec4<f32>(shade);
    return out;
}"#,
        ),
        ShaderUse::Forward { skinned: false },
        RenderLevel::Standard,
    )
    .unwrap_err();
    assert_eq!(error.line.map(|line| line.get()), Some(2), "{error}");
    assert!(error.function.is_none(), "{error}");
    assert!(error.message.contains("missing"), "{error}");
}

#[test]
fn invalid_hook_signatures_and_bindings_give_clear_errors() {
    for (source, expected) in [
        ("fn vertex() {}", "fn vertex(in: Vertex) -> Vertex"),
        (
            "@group(3) @binding(10) var<uniform> value: f32;",
            "binding 10 needs a uniform struct",
        ),
    ] {
        let error = compose_game_shader(
            &shader(source),
            ShaderUse::Forward { skinned: false },
            RenderLevel::Standard,
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains(SHADER) && error.contains(expected),
            "{error}"
        );
    }
}

#[test]
fn depth_variants_compose_a_vertex_hook_and_skip_the_color_hooks() {
    let source = shader(
        r#"
import phi::material::hooks::Vertex;
import phi::view::{clip, pixel_offset};

fn vertex(input: Vertex) -> Vertex {
    var out = input;
    out.clip = pixel_offset(clip(out.position), vec2<f32>(1.0, 0.0), 2.0);
    return out;
}

fn surface() {}
fn light() {}
"#,
    );
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        for skinned in [false, true] {
            compose_game_shader(
                &source,
                ShaderUse::Depth {
                    pass: DepthPass::Shadow,
                    skinned,
                },
                level,
            )
            .unwrap();
            if level == RenderLevel::Full {
                compose_game_shader(
                    &source,
                    ShaderUse::Depth {
                        pass: DepthPass::AmbientOcclusion,
                        skinned,
                    },
                    level,
                )
                .unwrap();
            }
        }
    }
}

#[test]
fn screen_shaders_reflect_only_frame_inputs_that_the_fragment_reads() {
    for (body, depth, normals) in [
        ("return color_at(s.pixel);", false, false),
        ("return vec4<f32>(depth_at(s.pixel));", true, false),
        ("return vec4<f32>(normal_at(s.pixel),1.0);", false, true),
    ] {
        let source = shader(&format!("import phi::screen::{{ScreenInput, color_at, depth_at, normal_at}};\nfn screen(s: ScreenInput) -> vec4<f32> {{ {body} }}"));
        for level in [RenderLevel::Full, RenderLevel::Standard] {
            let composed = compose_game_shader(&source, ShaderUse::Screen, level).unwrap();
            assert_eq!(composed.frame_inputs().depth, depth);
            assert_eq!(composed.frame_inputs().normals, normals);
        }
    }
}

#[test]
fn a_screen_shader_needs_a_screen_function() {
    let error =
        compose_game_shader(&shader(SURFACE), ShaderUse::Screen, RenderLevel::Full).unwrap_err();
    assert!(error.message.contains("fn screen"), "{error}");
}

const SKY_FUNCTION: &str = r#"
fn sky(input: phi::sky::SkyInput) -> vec3<f32> {
    return input.ray * 0.5 + vec3<f32>(0.5);
}
"#;

#[test]
fn a_sky_shader_composes_on_both_levels() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let composed = compose_game_shader(&shader(SKY_FUNCTION), ShaderUse::Sky, level).unwrap();
        assert!(composed.wgsl().contains("fn fs_sky"), "{level:?}");
    }
}

#[test]
fn a_sky_shader_needs_a_sky_function() {
    let error =
        compose_game_shader(&shader(SURFACE), ShaderUse::Sky, RenderLevel::Full).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("{SHADER}: a sky shader needs fn sky(input: SkyInput) -> vec3<f32>")
    );
}

#[test]
fn a_sky_shader_has_no_mesh_hooks() {
    let hooks = [
        "import phi::material::hooks::Vertex;\nfn vertex(v: Vertex) -> Vertex { return v; }",
        SURFACE,
        LIGHT,
    ];
    for hook in hooks {
        // WESL needs the imports of the hook before the functions.
        let source = shader(&format!("{hook}\n{SKY_FUNCTION}"));
        let error = compose_game_shader(&source, ShaderUse::Sky, RenderLevel::Full).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("{SHADER}: a sky shader has only fn sky"),
            "{hook}"
        );
    }
}

#[test]
fn a_shader_composes_to_the_same_text_each_time() {
    let uses = [
        ShaderUse::Forward { skinned: true },
        ShaderUse::Depth {
            pass: DepthPass::AmbientOcclusion,
            skinned: true,
        },
    ];
    for use_ in uses {
        for level in [RenderLevel::Full, RenderLevel::Standard] {
            if level == RenderLevel::Standard && matches!(use_, ShaderUse::Depth { .. }) {
                continue;
            }
            let first = compose_game_shader(&shader(SURFACE), use_, level).unwrap();
            for _ in 0..16 {
                let again = compose_game_shader(&shader(SURFACE), use_, level).unwrap();
                assert_eq!(
                    again.wgsl(),
                    first.wgsl(),
                    "{use_:?} at {level:?} gave a different text"
                );
            }
        }
    }
}
