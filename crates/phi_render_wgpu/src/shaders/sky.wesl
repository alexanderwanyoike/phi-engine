// The sky hook input follows the sky shaders of Godot 4 (MIT): EYEDIR, SCREEN_UV, POSITION,
// TIME, LIGHT0_DIRECTION, LIGHT0_COLOR and AT_CUBEMAP_PASS. See THIRD_PARTY.md.
struct SkyInput {
    ray: vec3<f32>,
    screen: vec2<f32>,
    camera_position: vec3<f32>,
    world_xy: vec2<f32>,
    time: f32,
    sun_direction: vec3<f32>,
    sun_color: vec3<f32>,
    zenith: vec3<f32>,
    horizon: vec3<f32>,
    horizon_glow: vec3<f32>,
    light_pass: bool,
};

// The built-in gradient. Each branch keeps the float operations of the shaders before the hook,
// so the pixels do not change.
fn default_sky(input: SkyInput) -> vec3<f32> {
    if input.light_pass {
        let height = clamp(input.ray.y, 0.0, 1.0);
        let glow = exp(-abs(input.ray.y) * 7.5);
        return mix(input.horizon, input.zenith, pow(height, 0.65)) + input.horizon_glow * glow;
    }
    let h = clamp(1.0 - input.screen.y, 0.0, 1.0);
    let curve = pow(h, 0.65);
    var color = mix(input.horizon, input.zenith, curve);
    let band = exp(-abs(input.screen.y - 0.52) * 7.5);
    color += input.horizon_glow * band;
    return color;
}

const PI: f32 = 3.141592653589793;

// The panorama coordinates of the Godot 4 sky shader (MIT), as PanoramaSkyMaterial reads them.
// See THIRD_PARTY.md.
fn panorama_uv(ray: vec3<f32>) -> vec2<f32> {
    var uv = vec2<f32>(atan2(ray.x, -ray.z), acos(ray.y));
    if uv.x < 0.0 {
        uv.x += PI * 2.0;
    }
    return uv / vec2<f32>(PI * 2.0, PI);
}
