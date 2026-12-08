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

const MAX_POINT_SHADOWS: u32 = 8u;
const MAX_SPOT_SHADOWS: u32 = 8u;

struct LocalMapUniform {
    clip_from_world: mat4x4<f32>,
    atlas_origin: vec2<f32>,
    slot_side: f32,
    padding: f32,
};

struct PointShadowUniform {
    light_index: u32,
    depth_bias: f32,
    normal_bias: f32,
    padding: f32,
    faces: array<LocalMapUniform, 6>,
};

struct SpotShadowUniform {
    light_index: u32,
    depth_bias: f32,
    normal_bias: f32,
    padding: f32,
    map: LocalMapUniform,
};

struct ShadowUniform {
    camera_depth: vec4<f32>,
    inverse_atlas_size: f32,
    depth_bias: f32,
    quality: u32,
    cascade_count: u32,
    cascades: array<CascadeUniform, MAX_CASCADES>,
    local_count: vec4<u32>,
    points: array<PointShadowUniform, MAX_POINT_SHADOWS>,
    spots: array<SpotShadowUniform, MAX_SPOT_SHADOWS>,
};
