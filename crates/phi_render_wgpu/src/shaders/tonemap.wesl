import super::color_grading::aces_tonemap;

@group(1) @binding(1)
var tony_lut: texture_3d<f32>;
@group(1) @binding(2)
var tony_sampler: sampler;

// KhronosGroup/ToneMapping PBR_Neutral/pbrNeutral.glsl at f5dc101149fc5c85c0f9852fe2ba438853e8a7d1, Apache-2.0.
fn pbr_neutral_tonemap(input_color: vec3<f32>) -> vec3<f32> {
    let start_compression = 0.8 - 0.04;
    let desaturation = 0.15;
    var color = input_color;
    let x = min(color.r, min(color.g, color.b));
    let offset = select(0.04, x - 6.25 * x * x, x < 0.08);
    color -= vec3<f32>(offset);
    let peak = max(color.r, max(color.g, color.b));
    if (peak < start_compression) {
        return color;
    }
    let d = 1.0 - start_compression;
    let new_peak = 1.0 - d * d / (peak + d - start_compression);
    color *= new_peak / peak;
    let g = 1.0 - 1.0 / (desaturation * (peak - new_peak) + 1.0);
    return mix(color, vec3<f32>(new_peak), g);
}

// Bevy 0.18.1 tonemapping_shared.wgsl, MIT/Apache-2.0. LUT by Tomasz Stachowiak, MIT.
fn tony_mc_mapface(stimulus: vec3<f32>) -> vec3<f32> {
    let uv = (stimulus / (stimulus + vec3<f32>(1.0))) * (47.0 / 48.0) + vec3<f32>(0.5 / 48.0);
    return textureSampleLevel(tony_lut, tony_sampler, clamp(uv, vec3<f32>(0.0), vec3<f32>(1.0)), 0.0).rgb;
}

fn tone_map(color: vec3<f32>, choice: u32) -> vec3<f32> {
    switch choice {
        case 1u: { return pbr_neutral_tonemap(max(color, vec3<f32>(0.0))); }
        case 2u: { return tony_mc_mapface(max(color, vec3<f32>(0.0))); }
        default: { return aces_tonemap(color); }
    }
}
