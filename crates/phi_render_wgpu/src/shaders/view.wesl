@if(!shadow_depth)
struct Scene3DUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_dir_intensity: vec4<f32>,
    sun_color: vec4<f32>,
    sky_ambient: vec4<f32>,
    ground_ambient: vec4<f32>,
    fog_color: vec4<f32>,
    fog_params: vec4<f32>,
    sky_light: vec4<f32>,
    view_size_time: vec4<f32>,
    sky_turn: vec4<f32>,
};

@if(!shadow_depth)
@group(0) @binding(0)
var<uniform> scene: Scene3DUniform;

@if(shadow_depth)
struct ShadowView {
    view_proj: mat4x4<f32>,
    size: vec4<f32>,
};

@if(shadow_depth)
@group(0) @binding(0)
var<uniform> shadow_view: ShadowView;

// Exponential distance fog, as the DistanceFog of Bevy (MIT or Apache 2.0). See Environment.
@if(!shadow_depth)
fn fog_amount(world_pos: vec3<f32>) -> f32 {
    let cam_dist = length(scene.camera_pos.xyz - world_pos);
    let fog_t = 1.0 - exp(-cam_dist * scene.fog_params.x);
    return clamp(fog_t * scene.fog_color.a, 0.0, 1.0);
}

fn clip_from_world() -> mat4x4<f32> {
    @if(shadow_depth)
    return shadow_view.view_proj;
    @else
    return scene.view_proj;
}

fn clip(position: vec3<f32>) -> vec4<f32> {
    return clip_from_world() * vec4<f32>(position, 1.0);
}

fn pixel_offset(position: vec4<f32>, direction: vec2<f32>, pixels: f32) -> vec4<f32> {
    @if(shadow_depth)
    let size = shadow_view.size.xy;
    @else
    let size = scene.view_size_time.xy;
    let offset = direction * vec2<f32>(2.0, -2.0) * (pixels * position.w) / size;
    return vec4<f32>(position.xy + offset, position.zw);
}
