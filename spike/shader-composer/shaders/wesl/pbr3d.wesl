import package::lighting::{PointLightGpu, eval_pbr_light, fresnel_schlick};

struct Scene3DUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_dir_intensity: vec4<f32>, // xyz direction (pointing toward scene), w intensity
    sun_color: vec4<f32>,
    sky_ambient: vec4<f32>,
    ground_ambient: vec4<f32>,
    point_light_count: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
    @if(!full_level) point_lights: array<PointLightGpu, 16>,
};

@group(0) @binding(0)
var<uniform> scene: Scene3DUniform;

// Full keeps the lights in a storage buffer. Standard (WebGL2) has no storage buffers.
@if(full_level) @group(0) @binding(1)
var<storage, read> point_lights: array<PointLightGpu>;

@if(full_level)
fn point_light(i: u32) -> PointLightGpu {
    return point_lights[i];
}
@else
fn point_light(i: u32) -> PointLightGpu {
    return scene.point_lights[i];
}

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
};

struct InstanceIn {
    @location(2) model_0: vec4<f32>,
    @location(3) model_1: vec4<f32>,
    @location(4) model_2: vec4<f32>,
    @location(5) model_3: vec4<f32>,
    @location(6) albedo: vec4<f32>,
    @location(7) emissive_str: vec4<f32>,  // rgb, emissive_strength
    @location(8) pbr_params: vec4<f32>,    // metallic, roughness, floor_grid_flag, pad
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) albedo: vec3<f32>,
    @location(3) emissive: vec3<f32>,
    @location(4) pbr: vec3<f32>, // metallic, roughness, grid_flag
};

@vertex
fn vs_main(v: VertexIn, inst: InstanceIn) -> VertexOut {
    let model = mat4x4<f32>(inst.model_0, inst.model_1, inst.model_2, inst.model_3);
    let world_pos = (model * vec4<f32>(v.position, 1.0)).xyz;

    // Normal matrix via upper-left 3x3 (handles uniform/non-uniform nicely when normalized)
    let rot_scale = mat3x3<f32>(
        inst.model_0.xyz,
        inst.model_1.xyz,
        inst.model_2.xyz,
    );
    let inv_scale = vec3<f32>(
        1.0 / max(length(rot_scale[0]), 0.0001),
        1.0 / max(length(rot_scale[1]), 0.0001),
        1.0 / max(length(rot_scale[2]), 0.0001),
    );
    let n_mat = mat3x3<f32>(
        rot_scale[0] * inv_scale.x * inv_scale.x,
        rot_scale[1] * inv_scale.y * inv_scale.y,
        rot_scale[2] * inv_scale.z * inv_scale.z,
    );

    var out: VertexOut;
    out.clip_pos = scene.view_proj * vec4<f32>(world_pos, 1.0);
    out.world_pos = world_pos;
    out.world_normal = normalize(n_mat * v.normal);
    out.albedo = inst.albedo.rgb;
    out.emissive = inst.emissive_str.rgb * inst.emissive_str.w;
    out.pbr = inst.pbr_params.xyz;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let metallic = clamp(in.pbr.x, 0.0, 1.0);
    let roughness = clamp(in.pbr.y, 0.06, 1.0);
    let f0 = mix(vec3<f32>(0.04), in.albedo, metallic);

    // 1. Directional Sunlight
    let sun_l = normalize(-scene.sun_dir_intensity.xyz);
    let sun_radiance = scene.sun_color.rgb * scene.sun_dir_intensity.w;
    var lo = eval_pbr_light(n, v, sun_l, sun_radiance, in.albedo, metallic, roughness, f0);

    // 2. Dynamic Point Lights
    let count = min(scene.point_light_count, 16u);
    for (var i = 0u; i < count; i = i + 1u) {
        let pl = point_light(i);
        let to_light = pl.pos_radius.xyz - in.world_pos;
        let dist = length(to_light);
        let radius = max(pl.pos_radius.w, 0.5);
        if (dist < radius) {
            let l = to_light / max(dist, 0.001);
            let falloff = clamp(1.0 - (dist / radius) * (dist / radius), 0.0, 1.0);
            let attenuation = (falloff * falloff) / (1.0 + dist * dist * 0.12);
            let radiance = pl.color_intensity.rgb * pl.color_intensity.w * attenuation;
            lo += eval_pbr_light(n, v, l, radiance, in.albedo, metallic, roughness, f0);
        }
    }

    // 3. Stylized Hemisphere Ambient + Rim Specular Reflection (UE4-inspired look on potatoes!)
    let hemi_t = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    let hemi_ambient = mix(scene.ground_ambient.rgb, scene.sky_ambient.rgb, hemi_t);
    let ambient_diffuse = hemi_ambient * in.albedo * (1.0 - metallic * 0.65);

    let r_dir = reflect(-v, n);
    let env_t = clamp(r_dir.y * 0.5 + 0.5, 0.0, 1.0);
    let env_spec = mix(scene.ground_ambient.rgb * 1.4, scene.sky_ambient.rgb * 2.2, env_t);
    let fresnel_env = fresnel_schlick(max(dot(n, v), 0.0), f0);
    let ambient_spec = env_spec * fresnel_env * (1.0 - roughness * 0.85);

    var color = ambient_diffuse + ambient_spec + lo + in.emissive;

    // Optional crisp architectural neon floor grid for Plane meshes
    if (in.pbr.z > 0.5) {
        let gp = in.world_pos.xz * 0.5;
        let fw = max(fwidth(gp), vec2<f32>(0.002));
        let grid_uv = abs(fract(gp - 0.5) - 0.5) / fw;
        let line = 1.0 - min(min(grid_uv.x, grid_uv.y), 1.0);
        let dist_fade = exp(-length(in.world_pos.xz) * 0.055);
        color += vec3<f32>(0.12, 0.72, 1.15) * line * dist_fade * 0.65;
    }

    // Subtle distance atmospheric fog into horizon color for depth
    let cam_dist = length(scene.camera_pos.xyz - in.world_pos);
    let fog_t = 1.0 - exp(-cam_dist * 0.016);
    let fog_color = vec3<f32>(0.06, 0.05, 0.14);
    color = mix(color, fog_color, clamp(fog_t * 0.55, 0.0, 0.65));

    return vec4<f32>(max(color, vec3<f32>(0.0)), 1.0);
}
