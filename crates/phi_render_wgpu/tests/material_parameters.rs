#![cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]

use phi_asset::AssetPath;
use phi_render::{MaterialParamSlot, MaterialUniformType, RenderLevel};
use phi_render_wgpu::game_shader::{compose_game_shader, ShaderUse};
use phi_scene::GameShaderSource;

fn shader(source: &str) -> GameShaderSource {
    let path = AssetPath::new("assets/shaders/paint.wesl").unwrap();
    GameShaderSource::from_bytes(&path, source.as_bytes()).unwrap()
}

#[test]
fn a_surface_hook_reads_a_parameter_buffer_and_texture_on_both_levels() {
    let source = shader(
        r#"
import phi::material::hooks::{Surface, SurfaceInput};

struct Params {
    gain: f32,
    shift: i32,
    bands: u32,
    uv_offset: vec2<f32>,
    emission: vec3<f32>,
    tint: vec4<f32>,
}

@group(3) @binding(10) var<uniform> params: Params;
@group(3) @binding(11) var paint_map: texture_2d<f32>;
@group(3) @binding(15) var paint_sampler: sampler;

fn surface(input: SurfaceInput) -> Surface {
    let uv = input.uv + params.uv_offset;
    let paint = textureSample(paint_map, paint_sampler, uv);
    var out = input.surface;
    out.albedo = paint * params.tint;
    out.emissive = params.emission * params.gain * f32(params.shift) / f32(params.bands);
    return out;
}
"#,
    );
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        for skinned in [false, true] {
            let composed =
                compose_game_shader(&source, ShaderUse::Forward { skinned }, level).unwrap();
            let module = naga::front::wgsl::parse_str(composed.wgsl()).unwrap();
            let bindings: std::collections::BTreeSet<_> = module
                .global_variables
                .iter()
                .filter_map(|(_, var)| var.binding)
                .filter(|binding| binding.group == 3)
                .map(|binding| binding.binding)
                .collect();
            assert_eq!(bindings, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 15].into());
            let layout = composed.material_layout();
            assert_eq!(layout.uniform_size, 64);
            assert!(layout.sampler);
            assert_eq!(
                layout.params.get("paintMap"),
                Some(&MaterialParamSlot::Texture { binding: 11 })
            );
            for (name, offset, kind) in [
                ("gain", 0, MaterialUniformType::F32),
                ("shift", 4, MaterialUniformType::I32),
                ("bands", 8, MaterialUniformType::U32),
                ("uvOffset", 16, MaterialUniformType::Vec2),
                ("emission", 32, MaterialUniformType::Vec3),
                ("tint", 48, MaterialUniformType::Color),
            ] {
                assert_eq!(
                    layout.params.get(name),
                    Some(&MaterialParamSlot::Uniform { offset, kind })
                );
            }
        }
    }
}

#[test]
fn a_material_refuses_bindings_outside_its_parameter_slots() {
    for (source, expected) in [
        (
            "@group(2) @binding(11) var paint: texture_2d<f32>;",
            "game bindings use group 3",
        ),
        (
            "@group(3) @binding(16) var paint: texture_2d<f32>;",
            "a material has at most 4 texture parameters",
        ),
        (
            "@group(3) @binding(11) var paint: texture_3d<f32>;",
            "binding 11 needs texture_2d<f32>",
        ),
        (
            "@group(3) @binding(15) var paint: sampler_comparison;",
            "binding 15 needs a sampler",
        ),
        (
            "struct Params { basis: mat2x2<f32> } @group(3) @binding(10) var<uniform> params: Params;",
            "parameter \"basis\" needs f32, i32, u32, vec2<f32>, vec3<f32> or vec4<f32>",
        ),
    ] {
        let error = compose_game_shader(&shader(source), ShaderUse::Forward { skinned: false }, RenderLevel::Standard)
            .unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
    }
}

#[test]
fn webgl_uniform_structs_match_the_padded_buffer_size() {
    let source = shader(
        r#"
import phi::screen::ScreenInput;
struct Params { @align(8) red: f32, green: f32 }
@group(3) @binding(10) var<uniform> params: Params;
fn screen(input: ScreenInput) -> vec4<f32> {
    return vec4<f32>(params.red,params.green,0.,1.);
}
"#,
    );
    let code = compose_game_shader(&source, ShaderUse::Screen, RenderLevel::Standard).unwrap();
    let module = naga::front::wgsl::parse_str(code.wgsl()).unwrap();
    let uniform = module
        .global_variables
        .iter()
        .map(|(_, var)| var)
        .find(|var| {
            var.binding
                .is_some_and(|binding| binding.group == 3 && binding.binding == 10)
        })
        .unwrap();
    let naga::TypeInner::Struct { span, members } = &module.types[uniform.ty].inner else {
        panic!("uniform struct")
    };
    assert_eq!(*span, 16);
    assert_eq!(members[1].offset, 4);
}

#[test]
fn a_shader_with_default_hooks_keeps_its_bindings_in_the_packaged_wgsl() {
    let source = shader("@group(3) @binding(11) var paint_map: texture_2d<f32>;");
    let code = compose_game_shader(
        &source,
        ShaderUse::Forward { skinned: false },
        RenderLevel::Standard,
    )
    .unwrap();
    let module = naga::front::wgsl::parse_str(code.wgsl()).unwrap();
    assert!(module.global_variables.iter().any(|(_, var)| {
        var.binding
            == Some(naga::ResourceBinding {
                group: 3,
                binding: 11,
            })
    }));
}

#[test]
fn texture_names_do_not_define_vertex_hooks() {
    let source = shader(
        "@group(3) @binding(11) var vertex: texture_2d<f32>;
         @group(3) @binding(12) var phi_default_vertex: texture_2d<f32>;",
    );
    let code = compose_game_shader(
        &source,
        ShaderUse::Forward { skinned: false },
        RenderLevel::Standard,
    )
    .unwrap();
    assert!(!code.declares_vertex_hook());
    assert_eq!(
        code.material_layout().params.get("vertex"),
        Some(&MaterialParamSlot::Texture { binding: 11 })
    );
}
