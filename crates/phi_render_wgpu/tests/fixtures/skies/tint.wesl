// A test sky of one colour, the tint param.
import phi::sky::SkyInput;

struct Params { tint: vec4<f32> }
@group(3) @binding(10) var<uniform> params: Params;

fn sky(input: SkyInput) -> vec3<f32> {
    return params.tint.rgb;
}
