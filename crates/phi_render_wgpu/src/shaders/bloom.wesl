@if(!full_level)
import super::color_grading::aces_tonemap;

struct BloomParams {
    texel_size: vec2<f32>,
    threshold: f32,
    knee: f32,
    filter_radius: f32,
    exposure: f32,
    max_input: f32,
    _pad2: f32,
};

@group(0) @binding(0)
var src_tex: texture_2d<f32>;
@group(0) @binding(1)
var src_sampler: sampler;
@group(0) @binding(2)
var<uniform> params: BloomParams;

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

fn soft_threshold(color: vec3<f32>, threshold: f32, knee: f32) -> vec3<f32> {
    let br = max(color.r, max(color.g, color.b));
    let k = max(knee, 0.0001);
    var soft = br - threshold + k;
    soft = clamp(soft, 0.0, 2.0 * k);
    soft = (soft * soft) / (4.0 * k);
    let contrib = max(soft, br - threshold) / max(br, 0.0001);
    return color * max(contrib, 0.0);
}

@fragment
fn fs_prefilter(in: VertexOut) -> @location(0) vec4<f32> {
    let ts = params.texel_size;
    // 4-tap box prefilter to suppress single-pixel fireflies
    let a = textureSample(src_tex, src_sampler, in.uv + vec2<f32>(-ts.x, -ts.y) * 0.5).rgb;
    let b = textureSample(src_tex, src_sampler, in.uv + vec2<f32>( ts.x, -ts.y) * 0.5).rgb;
    let c = textureSample(src_tex, src_sampler, in.uv + vec2<f32>(-ts.x,  ts.y) * 0.5).rgb;
    let d = textureSample(src_tex, src_sampler, in.uv + vec2<f32>( ts.x,  ts.y) * 0.5).rgb;
    let avg = (a + b + c + d) * 0.25;
    var threshold = params.threshold;
    var knee = params.knee;
    @if(!full_level) {
        // Bloom reads the display-linear Standard picture. Map the HDR threshold
        // and knee to the same display range before the existing filter.
        let lower = aces_tonemap(vec3<f32>(max(threshold - knee, 0.0) * params.exposure)).x;
        let upper = aces_tonemap(vec3<f32>((threshold + knee) * params.exposure)).x;
        threshold = aces_tonemap(vec3<f32>(threshold * params.exposure)).x;
        knee = (upper - lower) * 0.5;
    }
    let filtered = soft_threshold(max(avg, vec3<f32>(0.0)), threshold, knee);
    @if(full_level)
    return vec4<f32>(min(filtered, vec3<f32>(params.max_input)), 1.0);
    @else
    return vec4<f32>(filtered, 1.0);
}

@fragment
fn fs_downsample(in: VertexOut) -> @location(0) vec4<f32> {
    // Call of Duty 13-tap energy-preserving downsample
    let x = params.texel_size.x;
    let y = params.texel_size.y;
    let uv = in.uv;

    let a = textureSample(src_tex, src_sampler, uv + vec2<f32>(-2.0 * x,  2.0 * y)).rgb;
    let b = textureSample(src_tex, src_sampler, uv + vec2<f32>( 0.0,      2.0 * y)).rgb;
    let c = textureSample(src_tex, src_sampler, uv + vec2<f32>( 2.0 * x,  2.0 * y)).rgb;

    let d = textureSample(src_tex, src_sampler, uv + vec2<f32>(-2.0 * x,  0.0)).rgb;
    let e = textureSample(src_tex, src_sampler, uv).rgb;
    let f = textureSample(src_tex, src_sampler, uv + vec2<f32>( 2.0 * x,  0.0)).rgb;

    let g = textureSample(src_tex, src_sampler, uv + vec2<f32>(-2.0 * x, -2.0 * y)).rgb;
    let h = textureSample(src_tex, src_sampler, uv + vec2<f32>( 0.0,     -2.0 * y)).rgb;
    let i = textureSample(src_tex, src_sampler, uv + vec2<f32>( 2.0 * x, -2.0 * y)).rgb;

    let j = textureSample(src_tex, src_sampler, uv + vec2<f32>(-x,  y)).rgb;
    let k = textureSample(src_tex, src_sampler, uv + vec2<f32>( x,  y)).rgb;
    let l = textureSample(src_tex, src_sampler, uv + vec2<f32>(-x, -y)).rgb;
    let m = textureSample(src_tex, src_sampler, uv + vec2<f32>( x, -y)).rgb;

    var res = e * 0.125;
    res += (a + c + g + i) * 0.03125;
    res += (b + d + f + h) * 0.0625;
    res += (j + k + l + m) * 0.125;
    return vec4<f32>(max(res, vec3<f32>(0.0)), 1.0);
}

@fragment
fn fs_upsample(in: VertexOut) -> @location(0) vec4<f32> {
    // 9-tap tent filter (combined via additive blending onto next higher mip)
    let x = params.texel_size.x * params.filter_radius;
    let y = params.texel_size.y * params.filter_radius;
    let uv = in.uv;

    let a = textureSample(src_tex, src_sampler, uv + vec2<f32>(-x,  y)).rgb;
    let b = textureSample(src_tex, src_sampler, uv + vec2<f32>( 0.0, y)).rgb;
    let c = textureSample(src_tex, src_sampler, uv + vec2<f32>( x,  y)).rgb;

    let d = textureSample(src_tex, src_sampler, uv + vec2<f32>(-x,  0.0)).rgb;
    let e = textureSample(src_tex, src_sampler, uv).rgb;
    let f = textureSample(src_tex, src_sampler, uv + vec2<f32>( x,  0.0)).rgb;

    let g = textureSample(src_tex, src_sampler, uv + vec2<f32>(-x, -y)).rgb;
    let h = textureSample(src_tex, src_sampler, uv + vec2<f32>( 0.0, -y)).rgb;
    let i = textureSample(src_tex, src_sampler, uv + vec2<f32>( x, -y)).rgb;

    var res = e * 4.0;
    res += (b + d + f + h) * 2.0;
    res += (a + c + g + i);
    res *= (1.0 / 16.0);
    return vec4<f32>(res, 1.0);
}
