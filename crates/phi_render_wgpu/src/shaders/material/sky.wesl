import super::super::scene_color::scene_color;
import super::super::sky::SkyInput;
import super::sky_hook::hook_sky;

// One SkyView for each view and for each face of the sky light cube.
struct SkyView {
    // The turn into the space of the sky times the inverse of the projection times the view rotation.
    inverse_view_projection: mat4x4<f32>,
    camera_position: vec4<f32>,
    face_direction: vec4<f32>,
    face_right: vec4<f32>,
    face_down: vec4<f32>,
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    horizon_glow: vec4<f32>,
    sun_direction: vec4<f32>,
    sun_color: vec4<f32>,
    // 2D: camera x, camera y, half width, half height.
    plane: vec4<f32>,
    // Time, the scale of the light cube, the 2D flag.
    time_scale: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> sky_view: SkyView;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) screen: vec2<f32>,
};

@vertex
fn vs_sky(@builtin(vertex_index) index: u32) -> VertexOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );
    let p = positions[index];
    var out: VertexOut;
    out.position = vec4<f32>(p, 0.9999, 1.0);
    out.screen = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}

fn sky_input(ray: vec3<f32>, screen: vec2<f32>, world_xy: vec2<f32>, time: f32, light_pass: bool) -> SkyInput {
    return SkyInput(
        ray,
        screen,
        sky_view.camera_position.xyz,
        world_xy,
        time,
        sky_view.sun_direction.xyz,
        sky_view.sun_color.xyz,
        sky_view.zenith.rgb,
        sky_view.horizon.rgb,
        sky_view.horizon_glow.rgb,
        light_pass,
    );
}

@fragment
fn fs_sky(in: VertexOut) -> @location(0) vec4<f32> {
    let ndc = vec2<f32>(in.screen.x * 2.0 - 1.0, 1.0 - in.screen.y * 2.0);
    var ray = vec3<f32>(0.0, 0.0, -1.0);
    var world_xy = vec2<f32>(0.0);
    if sky_view.time_scale.z > 0.5 {
        world_xy = sky_view.plane.xy + ndc * sky_view.plane.zw;
    } else {
        let p = sky_view.inverse_view_projection * vec4<f32>(ndc, 0.5, 1.0);
        ray = normalize(p.xyz / p.w);
    }
    let color = hook_sky(sky_input(ray, in.screen, world_xy, sky_view.time_scale.x, false));
    return scene_color(color, 1.0, in.position.xy);
}

// The ray of a face is direction() of sky_cube_filter.wesl.
@fragment
fn fs_sky_light(in: VertexOut) -> @location(0) vec4<f32> {
    let p = in.screen * 2.0 - 1.0;
    let ray = normalize(sky_view.face_direction.xyz + sky_view.face_right.xyz * p.x + sky_view.face_down.xyz * p.y);
    let color = hook_sky(sky_input(ray, in.screen, vec2<f32>(0.0), 0.0, true));
    return vec4<f32>(max(color, vec3<f32>(0.0)) / sky_view.time_scale.y, 1.0);
}
