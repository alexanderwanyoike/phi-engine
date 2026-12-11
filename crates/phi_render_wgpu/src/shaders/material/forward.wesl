import super::super::scene_color::scene_color;
import super::super::mesh_vertex::MeshVertexIn;
import super::super::ibl_sampling::ibl_light;
import super::super::shadow_sampling::{point_visibility, spot_visibility, sun_visibility};
import super::mesh::{InstanceIn, VertexOut, mesh_vertex, scene};
import super::hooks::{Surface, SurfaceInput};
import super::builtin_hooks::hook_surface;
import super::surface::{base_color_texture, base_color_sampler, emissive_texture, emissive_sampler, material_uv, alpha, face_normal};

struct LocalLightGpu {
    pos_range: vec4<f32>,
    color_intensity: vec4<f32>,
    spot_direction: vec4<f32>,
    spot_cosines: vec4<f32>,
};

@group(0) @binding(1)
var<uniform> lights: array<LocalLightGpu, 256>;

@if(full_level)
@group(2) @binding(3)
var ao_visibility: texture_2d<f32>;

@vertex
fn vs_main(v: MeshVertexIn, inst: InstanceIn) -> VertexOut {
    return mesh_vertex(v, inst);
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

@fragment
fn fs_main(in: VertexOut, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    // Bevy 0.20.0 pbr_fragment.wesl (MIT or Apache-2.0): multiply the
    // linear factors by the sampled sRGB maps, per glTF.
    let uv = material_uv(in);
    let base = in.albedo * textureSample(base_color_texture, base_color_sampler, uv);
    let emissive = in.emissive * textureSample(emissive_texture, emissive_sampler, uv).rgb;
    let normal = face_normal(in, front_facing);
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let surface = hook_surface(SurfaceInput(
        in.world_pos,
        normal,
        v,
        in.uv,
        in.color,
        in.clip_pos.xy / scene.view_size_time.xy,
        scene.view_size_time.z,
        Surface(base, emissive, normal, clamp(in.pbr.x, 0.0, 1.0), clamp(in.pbr.y, 0.06, 1.0)),
    ));
    let coverage = alpha(in, surface.albedo.a);
    let n = surface.normal;
    let metallic = surface.metallic;
    let roughness = surface.roughness;
    let f0 = mix(vec3<f32>(0.04), surface.albedo.rgb, metallic);

    // 1. Directional Sunlight
    let sun_l = normalize(-scene.sun_dir_intensity.xyz);
    let sun_radiance = scene.sun_color.rgb * scene.sun_dir_intensity.w;
    var sun_shadow = 1.0;
    if in.pbr.z < 0.5 {
        sun_shadow = sun_visibility(in.world_pos, n, sun_l);
    }
    var lo = sun_shadow * eval_pbr_light(n, v, sun_l, sun_radiance, surface.albedo.rgb, metallic, roughness, f0);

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
            lo += visibility * eval_pbr_light(n, v, l, radiance, surface.albedo.rgb, metallic, roughness, f0);
        }
    }

    // 3. Stylized Hemisphere Ambient + Rim Specular Reflection (UE4-inspired look on potatoes!)
    let hemi_t = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    let hemi_ambient = mix(scene.ground_ambient.rgb, scene.sky_ambient.rgb, hemi_t);
    let ambient_diffuse = hemi_ambient * surface.albedo.rgb * (1.0 - metallic * 0.65);

    let r_dir = reflect(-v, n);
    let env_t = clamp(r_dir.y * 0.5 + 0.5, 0.0, 1.0);
    let env_spec = mix(scene.ground_ambient.rgb * 1.4, scene.sky_ambient.rgb * 2.2, env_t);
    let fresnel_env = F_Schlick_vec(f0, 1.0, clamp(dot(n, v), 0.0, 1.0));
    let ambient_spec = env_spec * fresnel_env * (1.0 - roughness * 0.85);

    let sky_light = ibl_light(n, v, surface.albedo.rgb, f0, metallic, roughness, scene.sky_light);
    @if(full_level)
    var indirect_visibility = 1.0;
    @if(full_level)
    if any(textureDimensions(ao_visibility) > vec2<u32>(1u)) {
        indirect_visibility = textureLoad(ao_visibility, vec2<i32>(in.clip_pos.xy), 0).r;
    }
    @if(full_level)
    var color = (ambient_diffuse + ambient_spec + sky_light) * indirect_visibility + lo + surface.emissive;
    @if(!full_level)
    var color = ambient_diffuse + ambient_spec + sky_light + lo + surface.emissive;

    // Exponential distance fog, as the DistanceFog of Bevy (MIT or Apache 2.0). See Environment.
    let cam_dist = length(scene.camera_pos.xyz - in.world_pos);
    let fog_t = 1.0 - exp(-cam_dist * scene.fog_params.x);
    color = mix(color, scene.fog_color.rgb, clamp(fog_t * scene.fog_color.a, 0.0, 1.0));

    return scene_color(max(color, vec3<f32>(0.0)), coverage, in.clip_pos.xy);
}
