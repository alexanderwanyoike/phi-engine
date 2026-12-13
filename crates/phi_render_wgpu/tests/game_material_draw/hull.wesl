import phi::material::hooks::{Surface, SurfaceInput, Vertex};
import phi::view::pixel_offset;
struct Params { width: f32, tint: vec4<f32> }
@group(3) @binding(10) var<uniform> params: Params;
fn vertex(input: Vertex) -> Vertex {
    var out = input;
    let n = input.smooth_normal.xy;
    out.clip = pixel_offset(input.clip, vec2<f32>(n.x, -n.y), params.width);
    return out;
}
fn surface(input: SurfaceInput) -> Surface {
    var out = input.surface;
    out.emissive = params.tint.rgb;
    return out;
}
