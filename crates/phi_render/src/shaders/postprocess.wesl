struct PostProcessUniform {
    bloom_intensity: f32,
    exposure: f32,
    saturation: f32,
    vibrance: f32,
    contrast: f32,
    bloom_enabled: f32,
    _pad0: f32,
    _pad1: f32,
};

@group(0) @binding(0)
var hdr_tex: texture_2d<f32>;
@group(0) @binding(1)
var bloom_tex: texture_2d<f32>;
@group(0) @binding(2)
var linear_sampler: sampler;
@group(0) @binding(3)
var<uniform> pp: PostProcessUniform;

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_fullscreen(@builtin(vertex_index) idx: u32) -> VertexOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );
    let p = positions[idx];
    var out: VertexOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}

// ACES Filmic Tonemapping (Narkowicz approximation — fast, hue-stable, UE4-like rolloff)
fn aces_tonemap(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn apply_color_grading(color_in: vec3<f32>) -> vec3<f32> {
    var col = color_in;

    // 1. Vibrance (smart saturation boost that favors less-saturated hues)
    let luma = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
    let max_c = max(col.r, max(col.g, col.b));
    let min_c = min(col.r, min(col.g, col.b));
    let sat_amount = max_c - min_c;
    let vib_boost = pp.vibrance * (1.0 - sat_amount);
    col = mix(vec3<f32>(luma), col, 1.0 + vib_boost);

    // 2. Global saturation
    let luma2 = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
    col = mix(vec3<f32>(luma2), col, pp.saturation);

    // 3. Contrast around mid-gray
    col = (col - vec3<f32>(0.5)) * pp.contrast + vec3<f32>(0.5);

    return clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    var hdr = textureSample(hdr_tex, linear_sampler, in.uv).rgb;
    if (pp.bloom_enabled > 0.5) {
        let bloom = textureSample(bloom_tex, linear_sampler, in.uv).rgb;
        hdr += bloom * pp.bloom_intensity;
    }

    hdr *= pp.exposure;
    var ldr = aces_tonemap(hdr);
    ldr = apply_color_grading(ldr);

    // Subtle cinematic vignette
    let centered = in.uv * 2.0 - vec2<f32>(1.0);
    let vignette = 1.0 - dot(centered, centered) * 0.14;
    ldr *= clamp(vignette, 0.72, 1.0);

    // Output linear RGB — target texture is Rgba8UnormSrgb / surface sRGB so hardware applies exact sRGB OETF
    return vec4<f32>(ldr, 1.0);
}
