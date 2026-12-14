@if(!full_level)
import super::color_grading::{PostProcessUniform, grade_display_color};

@if(!full_level)
import super::tonemap::tone_map;

@if(!full_level)
@group(1) @binding(0)
var<uniform> forward_pp: PostProcessUniform;

// Godot 4.4 Compatibility (MIT) applies tonemapping in the fragment shader when
// writing to sRGB. See THIRD_PARTY.md.
fn scene_color(rgb: vec3<f32>, alpha: f32, position: vec2<f32>) -> vec4<f32> {
    @if(full_level)
    // The Full scene is stored in Rgba16Float. Preserve finite radiance before the
    // format conversion so that a bright specular highlight cannot become infinity.
    return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(65504.0)), alpha);
    @else {
        if (forward_pp.raw_scene != 0u) {
            return vec4<f32>(rgb, alpha);
        }
        let color = tone_map(rgb * forward_pp.exposure, forward_pp.tonemap);
        if (forward_pp.grade_in_scene == 0u) {
            return vec4<f32>(color, alpha);
        }
        return vec4<f32>(grade_display_color(color, position / forward_pp.target_size, forward_pp), alpha);
    }
}
