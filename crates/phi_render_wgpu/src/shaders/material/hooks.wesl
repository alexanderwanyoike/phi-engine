// Hook types and defaults follow the spatial shader model of Godot 4.4 (MIT).
// See THIRD_PARTY.md.
struct Vertex {
    position: vec3<f32>,
    normal: vec3<f32>,
    smooth_normal: vec3<f32>,
    uv: vec2<f32>,
    color: vec4<f32>,
    clip: vec4<f32>,
};

struct Surface {
    albedo: vec4<f32>,
    emissive: vec3<f32>,
    normal: vec3<f32>,
    metallic: f32,
    roughness: f32,
};

struct SurfaceInput {
    world_position: vec3<f32>,
    normal: vec3<f32>,
    view: vec3<f32>,
    uv: vec2<f32>,
    color: vec4<f32>,
    screen: vec2<f32>,
    time: f32,
    surface: Surface,
};

struct LightInput {
    normal: vec3<f32>,
    view: vec3<f32>,
    light: vec3<f32>,
    light_color: vec3<f32>,
    attenuation: f32,
    shadow: f32,
    n_dot_l: f32,
    is_sun: bool,
    albedo: vec3<f32>,
    metallic: f32,
    roughness: f32,
};

struct LightOutput {
    diffuse: vec3<f32>,
    specular: vec3<f32>,
};

fn default_vertex(v: Vertex) -> Vertex {
    return v;
}

fn default_surface(s: SurfaceInput) -> Surface {
    return s.surface;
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

fn default_light(in: LightInput) -> LightOutput {
    let n_dot_l = in.n_dot_l;
    if (n_dot_l <= 0.0001) {
        return LightOutput(vec3<f32>(0.0), vec3<f32>(0.0));
    }
    let h = normalize(in.view + in.light);
    let n_dot_v = clamp(dot(in.normal, in.view), 0.0001, 1.0);
    let n_dot_h = clamp(dot(in.normal, h), 0.0, 1.0);
    let l_dot_h = clamp(dot(in.light, h), 0.0, 1.0);
    let alpha = perceptualRoughnessToRoughness(in.roughness);

    let d = D_GGX(alpha, n_dot_h);
    let visibility = V_SmithGGXCorrelated(alpha, n_dot_v, n_dot_l);
    let f0 = mix(vec3<f32>(0.04), in.albedo, in.metallic);
    let f90 = clamp(dot(f0, vec3<f32>(50.0 * 0.33)), 0.0, 1.0);
    let f = F_Schlick_vec(f0, f90, l_dot_h);

    let spec = d * visibility * f;
    let diffuse = in.albedo * (1.0 - in.metallic) * Fd_Burley(alpha, n_dot_v, n_dot_l, l_dot_h);
    let radiance = in.light_color * in.attenuation;
    return LightOutput(
        in.shadow * (diffuse * radiance * n_dot_l),
        in.shadow * (spec * radiance * n_dot_l),
    );
}
