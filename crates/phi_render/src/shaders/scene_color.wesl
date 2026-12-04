@if(!full_level)
import super::color_grading::{PostProcessUniform, tone_and_grade};

@if(!full_level)
@group(1) @binding(0)
var<uniform> forward_pp: PostProcessUniform;

// Godot 4.4 Compatibility (MIT) applies tonemapping in the fragment shader when
// writing to sRGB. See THIRD_PARTY.md.
fn scene_color(rgb: vec3<f32>, alpha: f32, position: vec2<f32>) -> vec4<f32> {
    @if(full_level)
    return vec4<f32>(rgb, alpha);
    @else
    return vec4<f32>(tone_and_grade(rgb, position / forward_pp.target_size, forward_pp), alpha);
}
