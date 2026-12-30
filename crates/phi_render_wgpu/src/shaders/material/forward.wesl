import super::super::scene_color::scene_color;
import super::super::mesh_vertex::MeshVertexIn;
import super::super::ibl_sampling::ibl_light;
import super::super::shadow_sampling::{point_visibility, spot_visibility, sun_visibility};
import super::super::view::{scene, fog_amount};
import super::mesh::{InstanceIn, VertexOut, mesh_vertex};
import super::hooks::{Surface, SurfaceInput, LightInput, F_Schlick_vec};
import super::builtin_hooks::{hook_surface, hook_light};
import super::surface::{base_color_texture, base_color_sampler, emissive_texture, emissive_sampler, metallic_roughness_texture, metallic_roughness_sampler, occlusion_texture, occlusion_sampler, normal_texture, normal_sampler, material_uv, alpha, face_normal, mapped_normal, is_unlit};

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

fn direct_light(
    surface: Surface,
    view: vec3<f32>,
    light: vec3<f32>,
    light_color: vec3<f32>,
    attenuation: f32,
    shadow: f32,
    is_sun: bool,
) -> vec3<f32> {
    let output = hook_light(LightInput(
        surface.normal,
        view,
        light,
        light_color,
        attenuation,
        shadow,
        clamp(dot(surface.normal, light), 0.0, 1.0),
        is_sun,
        surface.albedo.rgb,
        surface.metallic,
        surface.roughness,
    ));
    return output.diffuse + output.specular;
}

@fragment
fn fs_main(in: VertexOut, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    // Bevy 0.20.0 pbr_fragment.wesl (MIT or Apache-2.0): multiply the
    // linear factors by the sampled sRGB maps, per glTF.
    let uv = material_uv(in);
    let base = in.albedo * textureSample(base_color_texture, base_color_sampler, uv);
    let emissive = in.emissive * textureSample(emissive_texture, emissive_sampler, uv).rgb;
    // Bevy 0.18.1 pbr_fragment.wgsl (MIT or Apache 2.0): metal in blue, roughness in green.
    let metallic_roughness = textureSample(metallic_roughness_texture, metallic_roughness_sampler, uv);
    // glTF 2.0 occlusion: 1 + strength * (sample - 1), with the strength in material_flags.z.
    // The sample comes before the unlit return, because textureSample needs uniform control flow.
    let occlusion = 1.0 + bitcast<f32>(in.material_flags.z) * (textureSample(occlusion_texture, occlusion_sampler, uv).r - 1.0);
    let normal_map = textureSample(normal_texture, normal_sampler, uv).rgb;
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
        Surface(
            base,
            emissive,
            mapped_normal(in, front_facing, normal_map),
            clamp(in.pbr.x * metallic_roughness.b, 0.0, 1.0),
            clamp(in.pbr.y * metallic_roughness.g, 0.06, 1.0),
        ),
    ));
    let coverage = alpha(in, surface.albedo.a);
    // Bevy 0.18.1 StandardMaterial::unlit (MIT or Apache 2.0).
    if is_unlit(in) {
        return fogged_scene_color(in, surface.albedo.rgb + surface.emissive, coverage);
    }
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
    var lo = direct_light(surface, v, sun_l, sun_radiance, 1.0, sun_shadow, true);

    // 2. Point and spot lights. The light list design comes from Godot Engine 4.4-stable (MIT). See
    // THIRD_PARTY.md. As in Godot, the loop has a fixed bound and stops at the light count.
    // With the light count as the bound, the Intel UHD (TGL GT1) GPU hung on Vulkan.
    for (var i = 0u; i < 16u; i = i + 1u) {
        if (i >= in.material_flags.w) {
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
            let light_color = pl.color_intensity.rgb * pl.color_intensity.w;
            var visibility = 1.0;
            if in.pbr.z < 0.5 {
                if pl.spot_direction.w > 0.0 {
                    visibility = spot_visibility(index, in.world_pos, n, pl.pos_range.xyz, pl.spot_direction.xyz);
                } else {
                    visibility = point_visibility(index, in.world_pos, n, pl.pos_range.xyz);
                }
            }
            lo += direct_light(surface, v, l, light_color, attenuation * spot_attenuation, visibility, false);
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

    let sky_light = ibl_light(n, v, surface.albedo.rgb, f0, metallic, roughness, scene.sky_light, scene.sky_turn.xy);
    @if(full_level)
    var indirect_visibility = 1.0;
    @if(full_level)
    if any(textureDimensions(ao_visibility) > vec2<u32>(1u)) {
        indirect_visibility = textureLoad(ao_visibility, vec2<i32>(in.clip_pos.xy), 0).r;
    }
    // Bevy 0.18.1 pbr_fragment.wgsl (MIT or Apache 2.0): the darker of the map and SSAO.
    @if(full_level)
    var color = (ambient_diffuse + ambient_spec + sky_light) * min(occlusion, indirect_visibility) + lo + surface.emissive;
    @if(!full_level)
    var color = (ambient_diffuse + ambient_spec + sky_light) * occlusion + lo + surface.emissive;

    return fogged_scene_color(in, color, coverage);
}

fn fogged_scene_color(in: VertexOut, color: vec3<f32>, coverage: f32) -> vec4<f32> {
    let fogged = mix(color, scene.fog_color.rgb, fog_amount(in.world_pos));
    return scene_color(max(fogged, vec3<f32>(0.0)), coverage, in.clip_pos.xy);
}
