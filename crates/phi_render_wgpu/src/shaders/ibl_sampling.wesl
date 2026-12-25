// Bevy 0.18.1 (MIT or Apache-2.0), pbr_lighting.wgsl F_AB and environment_map.wgsl.
// Karis, Physically Based Shading on Mobile: https://www.unrealengine.com/en-US/blog/physically-based-shading-on-mobile
@group(0) @binding(2) var sky_irradiance: texture_cube<f32>;
@group(0) @binding(3) var sky_radiance: texture_cube<f32>;
@group(0) @binding(4) var sky_sampler: sampler;

fn env_brdf(roughness: f32, n_dot_v: f32) -> vec2<f32> {
    let c0 = vec4<f32>(-1.0, -0.0275, -0.572, 0.022);
    let c1 = vec4<f32>(1.0, 0.0425, 1.04, -0.04);
    let r = roughness * c0 + c1;
    let a004 = min(r.x * r.x, exp2(-9.28 * n_dot_v)) * r.x + r.y;
    return vec2<f32>(-1.04, 1.04) * a004 + r.zw;
}

// The sky turns about its own Y axis first, and then the light tilts about world X. So the sample
// takes away the tilt first, and then the turn.
fn sky_direction(direction: vec3<f32>, rotation: vec2<f32>, turn: vec2<f32>) -> vec3<f32> {
    // The procedural sky is symmetric about Y. Tilt it about world X to rotate its gradient.
    let s = rotation.x;
    let c = rotation.y;
    let tilted = vec3<f32>(direction.x, c * direction.y + s * direction.z, -s * direction.y + c * direction.z);
    let sky = vec3<f32>(turn.y * tilted.x - turn.x * tilted.z, tilted.y, turn.x * tilted.x + turn.y * tilted.z);
    return cube_direction(sky);
}

// Bevy 0.18.1 environment_map.wgsl: cube maps are left-handed, so Z turns. The drawn light cubes
// use the same rule (SkyLight::prepare), so a file cube and a drawn cube point the same way.
fn cube_direction(world: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(world.xy, -world.z);
}

fn ibl_light(n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, f0: vec3<f32>,
    metal: f32, roughness: f32, sky_params: vec4<f32>, sky_turn: vec2<f32>) -> vec3<f32> {
    if sky_params.x <= 0.0 { return vec3<f32>(0.0); }
    let ndotv = clamp(dot(n, v), 0.0, 1.0);
    let ab = env_brdf(roughness, ndotv);
    let f_ss_ess = f0 * ab.x + ab.y;
    let e_ms = 1.0 - (ab.x + ab.y);
    let f_avg = f0 + (1.0 - f0) / 21.0;
    let f_ms_ems = f_ss_ess * f_avg / max(vec3<f32>(0.0001), 1.0 - e_ms * f_avg) * e_ms;
    let kd = albedo * (1.0 - metal) * (1.0 - (f_ss_ess + f_ms_ems));
    let diffuse = textureSampleLevel(sky_irradiance, sky_sampler, sky_direction(n, sky_params.yz, sky_turn), 0.0).rgb;
    let direction = sky_direction(reflect(-v, n), sky_params.yz, sky_turn);
    let specular = textureSampleLevel(sky_radiance, sky_sampler, direction, roughness * sky_params.w).rgb;
    return max((f_ms_ems + kd) * diffuse + f_ss_ess * specular, vec3<f32>(0.0)) * sky_params.x;
}
