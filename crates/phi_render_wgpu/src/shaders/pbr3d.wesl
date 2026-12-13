import super::scene_color::scene_color;
import super::mesh_vertex::{MeshVertexIn, mesh_world, skin_in};
import super::ibl_sampling::{ibl_light, sky_diffuse};
import super::shadow_sampling::{point_visibility, spot_visibility, sun_visibility};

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
    fog_density: f32,
    cel_lighting: u32,
    sky_light: vec4<f32>, // intensity, sin, cos, last mip
    view_size: vec4<f32>, // xy: view width and height
};

@group(0) @binding(0)
var<uniform> scene: Scene3DUniform;

@group(0) @binding(1)
var<uniform> lights: array<LocalLightGpu, 256>;

@if(full_level)
@group(2) @binding(3)
var ao_visibility: texture_2d<f32>;

@group(3) @binding(0) var base_color_texture: texture_2d<f32>;
@group(3) @binding(1) var base_color_sampler: sampler;
@group(3) @binding(2) var emissive_texture: texture_2d<f32>;
@group(3) @binding(3) var emissive_sampler: sampler;

struct InstanceIn {
    @location(2) model_0: vec4<f32>,
    @location(3) model_1: vec4<f32>,
    @location(4) model_2: vec4<f32>,
    @location(5) model_3: vec4<f32>,
    @location(6) albedo: vec4<f32>,
    @location(7) emissive_str: vec4<f32>,  // rgb, emissive_strength
    @location(8) pbr_params: vec4<f32>,    // metallic, roughness, skip shadows, alpha cutoff
    @location(9) light_indices: vec4<u32>, // four 8-bit point light indices in each word
    @location(10) light_count: u32,
    @location(13) material_flags: vec3<u32>, // alpha mode, mirrored transform, screen mapping
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) albedo: vec4<f32>,
    @location(3) emissive: vec3<f32>,
    @location(4) pbr: vec4<f32>, // metallic, roughness, skip shadows, alpha cutoff
    // The GLSL back end of naga cannot use the first vertex, and all vertices of an instance
    // have the same light list, so any vertex is correct.
    @location(5) @interpolate(flat, either) light_indices: vec4<u32>,
    @location(6) @interpolate(flat, either) light_count: u32,
    @location(7) @interpolate(flat, either) material_flags: vec3<u32>,
    @location(8) uv: vec2<f32>,
};


@vertex
fn vs_main(v: MeshVertexIn, inst: InstanceIn) -> VertexOut {
    let model = mat4x4<f32>(inst.model_0, inst.model_1, inst.model_2, inst.model_3);
    let world = mesh_world(v.position, v.normal, model, skin_in(v));

    var out: VertexOut;
    out.clip_pos = scene.view_proj * vec4<f32>(world.position, 1.0);
    out.world_pos = world.position;
    out.world_normal = world.normal;
    out.albedo = inst.albedo;
    out.emissive = inst.emissive_str.rgb * inst.emissive_str.w;
    out.pbr = inst.pbr_params;
    out.material_flags = inst.material_flags;
    out.light_indices = inst.light_indices;
    out.light_count = inst.light_count;
    out.uv = v.uv;
    return out;
}

const PI: f32 = 3.14159265;

// Bevy 0.18.1, pbr_lighting.wgsl (MIT or Apache 2.0). These Filament-based
// functions use alpha roughness, not the material's perceptual roughness.
// Fd_Burley takes scalar arguments instead of Bevy's lighting structures.
// See THIRD_PARTY.md.
fn D_GGX(roughness: f32, NdotH: f32) -> f32 {
    let oneMinusNdotHSquared = 1.0 - NdotH * NdotH;
    let a = NdotH * roughness;
    let k = roughness / (oneMinusNdotHSquared + a * a);
    let d = k * k * (1.0 / PI);
    return d;
}


fn V_SmithGGXCorrelated(roughness: f32, NdotV: f32, NdotL: f32) -> f32 {
    let a2 = roughness * roughness;
    let lambdaV = NdotL * sqrt((NdotV - a2 * NdotV) * NdotV + a2);
    let lambdaL = NdotV * sqrt((NdotL - a2 * NdotL) * NdotL + a2);
    let v = 0.5 / (lambdaV + lambdaL);
    return v;
}


fn F_Schlick_vec(f0: vec3<f32>, f90: f32, VdotH: f32) -> vec3<f32> {
    // not using mix to keep the vec3 and float versions identical
    return f0 + (f90 - f0) * pow(1.0 - VdotH, 5.0);
}


fn F_Schlick(f0: f32, f90: f32, VdotH: f32) -> f32 {
    // not using mix to keep the vec3 and float versions identical
    return f0 + (f90 - f0) * pow(1.0 - VdotH, 5.0);
}


fn perceptualRoughnessToRoughness(perceptualRoughness: f32) -> f32 {
    // clamp perceptual roughness to prevent precision problems
    // According to Filament design 0.089 is recommended for mobile
    // Filament uses 0.045 for non-mobile
    let clampedPerceptualRoughness = clamp(perceptualRoughness, 0.089, 1.0);
    return clampedPerceptualRoughness * clampedPerceptualRoughness;
}


fn Fd_Burley(roughness: f32, NdotV: f32, NdotL: f32, LdotH: f32) -> f32 {
    let f90 = 0.5 + 2.0 * roughness * LdotH * LdotH;
    let lightScatter = F_Schlick(1.0, f90, NdotL);
    let viewScatter = F_Schlick(1.0, f90, NdotV);
    return lightScatter * viewScatter * (1.0 / PI);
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
    let n_dot_l = clamp(dot(n, l), 0.0, 1.0);
    if (n_dot_l <= 0.0001) {
        return vec3<f32>(0.0);
    }
    let h = normalize(v + l);
    let n_dot_v = clamp(dot(n, v), 0.0001, 1.0);
    let n_dot_h = clamp(dot(n, h), 0.0, 1.0);
    let l_dot_h = clamp(dot(l, h), 0.0, 1.0);
    let alpha = perceptualRoughnessToRoughness(roughness);

    let d = D_GGX(alpha, n_dot_h);
    let visibility = V_SmithGGXCorrelated(alpha, n_dot_v, n_dot_l);
    let f90 = clamp(dot(f0, vec3<f32>(50.0 * 0.33)), 0.0, 1.0);
    let f = F_Schlick_vec(f0, f90, l_dot_h);

    let spec = d * visibility * f;
    let diffuse = albedo * (1.0 - metallic) * Fd_Burley(alpha, n_dot_v, n_dot_l, l_dot_h);
    return (diffuse + spec) * radiance * n_dot_l;
}

fn face_normal(in: VertexOut, front_facing: bool) -> vec3<f32> {
    let normal = normalize(in.world_normal);
    return select(-normal, normal, front_facing != (in.material_flags.y != 0u));
}

fn alpha(in: VertexOut, base_alpha: f32) -> f32 {
    if in.material_flags.x == 1u && base_alpha < in.pbr.w {
        discard;
    }
    return select(1.0, clamp(base_alpha, 0.0, 1.0), in.material_flags.x == 2u);
}

// Bevy 0.20.0 screen_space_texture_material.wesl (MIT or Apache 2.0).
// Phi uses normalized pixel coordinates to sample targets of any size.
fn material_uv(in: VertexOut) -> vec2<f32> {
    return select(in.uv, in.clip_pos.xy / scene.view_size.xy, in.material_flags.z != 0u);
}

@fragment
fn fs_main(in: VertexOut, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    // Bevy 0.20.0 pbr_fragment.wesl (MIT or Apache-2.0): multiply the
    // linear factors by the sampled sRGB maps, per glTF.
    let uv = material_uv(in);
    let base = in.albedo * textureSample(base_color_texture, base_color_sampler, uv);
    let emissive = in.emissive * textureSample(emissive_texture, emissive_sampler, uv).rgb;
    let coverage = alpha(in, base.a);
    if in.material_flags.z != 0u {
        return scene_color(emissive, coverage, in.clip_pos.xy);
    }
    let n = face_normal(in, front_facing);
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let metallic = clamp(in.pbr.x, 0.0, 1.0);
    let roughness = clamp(in.pbr.y, 0.06, 1.0);
    let f0 = mix(vec3<f32>(0.04), base.rgb, metallic);

    // 1. Directional Sunlight
    let sun_l = normalize(-scene.sun_dir_intensity.xyz);
    let sun_radiance = scene.sun_color.rgb * scene.sun_dir_intensity.w;
    var sun_shadow = 1.0;
    if in.pbr.z < 0.5 {
        sun_shadow = sun_visibility(in.world_pos, n, sun_l);
    }
    let gloss = max(metallic, 1.0 - smoothstep(0.16, 0.68, roughness));
    let matte_weight = select(0.0, 1.0 - gloss, scene.cel_lighting != 0u);
    var local_lighting = vec3<f32>(0.0);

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
            var visibility = 1.0;
            if in.pbr.z < 0.5 {
                if pl.spot_direction.w > 0.0 {
                    visibility = spot_visibility(index, in.world_pos, n, pl.pos_range.xyz, pl.spot_direction.xyz);
                } else {
                    visibility = point_visibility(index, in.world_pos, n, pl.pos_range.xyz);
                }
            }
            let local_pbr = eval_pbr_light(n, v, l, radiance, base.rgb, metallic, roughness, f0);
            let local_diffuse = base.rgb * radiance * (max(dot(n, l), 0.0) / 3.14159265);
            local_lighting += visibility * mix(local_pbr, local_diffuse, matte_weight);
        }
    }

    // 3. Stylized Hemisphere Ambient + Rim Specular Reflection (UE4-inspired look on potatoes!)
    let hemi_t = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    let hemi_ambient = mix(scene.ground_ambient.rgb, scene.sky_ambient.rgb, hemi_t);
    let ambient_diffuse = hemi_ambient * base.rgb * (1.0 - metallic * 0.65);

    let r_dir = reflect(-v, n);
    let env_t = clamp(r_dir.y * 0.5 + 0.5, 0.0, 1.0);
    let env_spec = mix(scene.ground_ambient.rgb * 1.4, scene.sky_ambient.rgb * 2.2, env_t);
    let fresnel_env = F_Schlick_vec(f0, 1.0, clamp(dot(n, v), 0.0, 1.0));
    let ambient_spec = env_spec * fresnel_env * (1.0 - roughness * 0.85);

    let sky_light = ibl_light(n, v, base.rgb, f0, metallic, roughness, scene.sky_light);
    var indirect_visibility = 1.0;
    @if(full_level)
    if any(textureDimensions(ao_visibility) > vec2<u32>(1u)) {
        indirect_visibility = textureLoad(ao_visibility, vec2<i32>(in.clip_pos.xy), 0).r;
    }
    // Quantize the diffuse angle, not the shadow filter's fractional coverage.
    let band = smoothstep(0.16, 0.28, dot(n, sun_l));
    let direct = base.rgb * sun_radiance * (0.31 * band * sun_shadow);
    let sky_fill = base.rgb * sky_diffuse(n, scene.sky_light) * scene.sky_light.x;
    let fill = (ambient_diffuse + sky_fill) * mix(0.72, 1.0, indirect_visibility);
    let matte = fill + direct;
    let reflected = (ambient_diffuse + ambient_spec + sky_light) * indirect_visibility
        + sun_shadow * eval_pbr_light(n, v, sun_l, sun_radiance, base.rgb, metallic, roughness, f0);
    let surface = mix(reflected, matte, matte_weight);
    var color = surface + local_lighting + emissive;

    // Exponential distance fog, as the DistanceFog of Bevy (MIT or Apache 2.0). See Environment.
    let cam_dist = length(scene.camera_pos.xyz - in.world_pos);
    let fog_t = 1.0 - exp(-cam_dist * scene.fog_density);
    color = mix(color, scene.fog_color.rgb, clamp(fog_t * scene.fog_color.a, 0.0, 1.0));

    return scene_color(max(color, vec3<f32>(0.0)), coverage, in.clip_pos.xy);
}

@if(full_level)
@fragment
fn fs_ao_prepass(in: VertexOut, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    let base_alpha = in.albedo.a * textureSample(base_color_texture, base_color_sampler, material_uv(in)).a;
    return vec4<f32>(face_normal(in, front_facing) * 0.5 + 0.5, alpha(in, base_alpha));
}
