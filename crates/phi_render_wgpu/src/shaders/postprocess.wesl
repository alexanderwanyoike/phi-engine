import super::color_grading::{PostProcessUniform, grade_display_color};
@if(full_level)
import super::tonemap::tone_map;

@group(0) @binding(0)
var scene_tex: texture_2d<f32>;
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

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    var color = textureSample(scene_tex, linear_sampler, in.uv).rgb;
    if (pp.bloom_enabled != 0u) {
        let bloom = textureSample(bloom_tex, linear_sampler, in.uv).rgb;
        color += bloom * pp.bloom_intensity;
    }

    @if(full_level)
    return vec4<f32>(grade_display_color(tone_map(color * pp.exposure, pp.tonemap), in.uv, pp), 1.0);
    @else {
        let display_color = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));
        return vec4<f32>(grade_display_color(display_color, in.uv, pp), 1.0);
    }
}
