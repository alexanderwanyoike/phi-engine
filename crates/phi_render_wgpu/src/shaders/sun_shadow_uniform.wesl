struct CascadeUniform {
    clip_from_world: mat4x4<f32>,
    atlas_origin: vec2<f32>,
    slot_side: f32,
    normal_offset: f32,
    near: f32,
    far: f32,
    padding: vec2<f32>,
};

const MAX_CASCADES: u32 = 4u;

struct SunShadowUniform {
    camera_depth: vec4<f32>,
    inverse_atlas_size: f32,
    depth_bias: f32,
    quality: u32,
    cascade_count: u32,
    cascades: array<CascadeUniform, MAX_CASCADES>,
};
