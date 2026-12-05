import super::scene_color::scene_color;

struct LocalLightGpu {
    pos_range: vec4<f32>,
    color_intensity: vec4<f32>,
    spot_direction: vec4<f32>,
    spot_cosines: vec4<f32>,
};

struct Scene3DUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_dir_intensity: vec4<f32>, // xyz direction (pointing toward scene), w intensity
    sun_color: vec4<f32>,
    sky_ambient: vec4<f32>,
    ground_ambient: vec4<f32>,
    fog_color: vec4<f32>,
    fog_params: vec4<f32>, // x: density
};

@group(0) @binding(0)
var<uniform> scene: Scene3DUniform;

@group(0) @binding(1)
var<uniform> lights: array<LocalLightGpu, 256>;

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
    @location(8) pbr_params: vec4<f32>,    // metallic, roughness, pad, pad
    @location(9) light_indices: vec4<u32>, // four 8-bit point light indices in each word
    @location(10) light_count: u32,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) albedo: vec3<f32>,
    @location(3) emissive: vec3<f32>,
    @location(4) pbr: vec2<f32>, // metallic, roughness
    // The GLSL back end of naga cannot use the first vertex, and all vertices of an instance
    // have the same light list, so any vertex is correct.
    @location(5) @interpolate(flat, either) light_indices: vec4<u32>,
    @location(6) @interpolate(flat, either) light_count: u32,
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
    out.pbr = inst.pbr_params.xy;
    out.light_indices = inst.light_indices;
    out.light_count = inst.light_count;
    return out;
}

const PI: f32 = 3.14159265;

fn distribution_ggx(n_dot_h: f32, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let denom = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    return a2 / max(PI * denom * denom, 0.0001);
}

fn geometry_schlick_ggx(n_dot_v: f32, roughness: f32) -> f32 {
    let r = roughness + 1.0;
    let k = (r * r) / 8.0;
    return n_dot_v / max(n_dot_v * (1.0 - k) + k, 0.0001);
}

fn geometry_smith(n_dot_v: f32, n_dot_l: f32, roughness: f32) -> f32 {
    return geometry_schlick_ggx(n_dot_v, roughness) * geometry_schlick_ggx(n_dot_l, roughness);
}

fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
    return f0 + (vec3<f32>(1.0) - f0) * pow(clamp(1.0 - cos_theta, 0.0, 1.0), 5.0);
}

fn eval_pbr_light(
    n: vec3<f32>,
    v: vec3<f32>,
    l: vec3<f32>,
    radiance: vec3<f32>,
    albedo: vec3<f32>,
    metallic: f32,
    roughness: f32,
    f0: vec3<f32>,
) -> vec3<f32> {
    let n_dot_l = max(dot(n, l), 0.0);
    if (n_dot_l <= 0.0001) {
        return vec3<f32>(0.0);
    }
    let h = normalize(v + l);
    let n_dot_v = max(dot(n, v), 0.001);
    let n_dot_h = max(dot(n, h), 0.0);
    let h_dot_v = max(dot(h, v), 0.0);

    let ndf = distribution_ggx(n_dot_h, roughness);
    let g = geometry_smith(n_dot_v, n_dot_l, roughness);
    let f = fresnel_schlick(h_dot_v, f0);

    let spec = (ndf * g * f) / max(4.0 * n_dot_v * n_dot_l, 0.001);
    let k_d = (vec3<f32>(1.0) - f) * (1.0 - metallic);
    return (k_d * albedo / PI + spec) * radiance * n_dot_l;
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

    // 2. Point and spot lights. The light list design comes from Godot Engine 4.4-stable (MIT). See
    // THIRD_PARTY.md. As in Godot, the loop has a fixed bound and stops at the light count.
    // With the light count as the bound, the Intel UHD (TGL GT1) GPU hung on Vulkan.
    for (var i = 0u; i < 16u; i = i + 1u) {
        if (i >= in.light_count) {
            break;
        }
        let index = (in.light_indices[i / 4u] >> ((i % 4u) * 8u)) & 0xffu;
        let pl = lights[index];
        let to_light = pl.pos_range.xyz - in.world_pos;
        let dist = length(to_light);
        let radius = pl.pos_range.w;
        if (dist < radius) {
            let l = to_light / max(dist, 0.001);
            let falloff = clamp(1.0 - (dist / radius) * (dist / radius), 0.0, 1.0);
            let attenuation = (falloff * falloff) / (1.0 + dist * dist * 0.12);
            var spot_attenuation = 1.0;
            if (pl.spot_direction.w > 0.0) {
                // Bevy 0.18.1 (MIT/Apache-2.0), pbr_lighting.wgsl: Filament cone attenuation.
                let cd = dot(-pl.spot_direction.xyz, l);
                if (cd >= pl.spot_cosines.x) {
                    spot_attenuation = 1.0;
                } else if (cd <= pl.spot_cosines.y) {
                    spot_attenuation = 0.0;
                } else {
                    let angular = (cd - pl.spot_cosines.y) / (pl.spot_cosines.x - pl.spot_cosines.y);
                    spot_attenuation = angular * angular;
                }
            }
            let radiance = pl.color_intensity.rgb * pl.color_intensity.w * attenuation * spot_attenuation;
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

    // Exponential distance fog, as the DistanceFog of Bevy (MIT or Apache 2.0). See Environment.
    let cam_dist = length(scene.camera_pos.xyz - in.world_pos);
    let fog_t = 1.0 - exp(-cam_dist * scene.fog_params.x);
    color = mix(color, scene.fog_color.rgb, clamp(fog_t * scene.fog_color.a, 0.0, 1.0));

    return scene_color(max(color, vec3<f32>(0.0)), 1.0, in.clip_pos.xy);
}
