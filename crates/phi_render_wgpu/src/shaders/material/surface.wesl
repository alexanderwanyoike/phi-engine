import super::super::view::scene;
import super::mesh::VertexOut;

@group(3) @binding(0) var base_color_texture: texture_2d<f32>;
@group(3) @binding(1) var base_color_sampler: sampler;
@group(3) @binding(2) var emissive_texture: texture_2d<f32>;
@group(3) @binding(3) var emissive_sampler: sampler;
@group(3) @binding(4) var metallic_roughness_texture: texture_2d<f32>;
@group(3) @binding(5) var metallic_roughness_sampler: sampler;
@group(3) @binding(6) var occlusion_texture: texture_2d<f32>;
@group(3) @binding(7) var occlusion_sampler: sampler;

// The bits of material_flags.x, as mesh_draw.rs packs them.
const ALPHA_MODE_BITS: u32 = 3u;
const MIRRORED_FLAG: u32 = 4u;
const SCREEN_MAPPING_FLAG: u32 = 8u;
const UNLIT_FLAG: u32 = 16u;

fn face_normal(in: VertexOut, front_facing: bool) -> vec3<f32> {
    let normal = normalize(in.world_normal);
    return select(-normal, normal, front_facing != ((in.material_flags.x & MIRRORED_FLAG) != 0u));
}

fn alpha(in: VertexOut, base_alpha: f32) -> f32 {
    let alpha_mode = in.material_flags.x & ALPHA_MODE_BITS;
    if alpha_mode == 1u && base_alpha < in.pbr.w {
        discard;
    }
    return select(1.0, clamp(base_alpha, 0.0, 1.0), alpha_mode == 2u);
}

fn is_unlit(in: VertexOut) -> bool {
    return (in.material_flags.x & UNLIT_FLAG) != 0u;
}

// Bevy 0.20.0 screen_space_texture_material.wesl (MIT or Apache 2.0).
// Phi uses normalized pixel coordinates to sample targets of any size.
fn material_uv(in: VertexOut) -> vec2<f32> {
    return select(in.uv, in.clip_pos.xy / scene.view_size_time.xy, (in.material_flags.x & SCREEN_MAPPING_FLAG) != 0u);
}
