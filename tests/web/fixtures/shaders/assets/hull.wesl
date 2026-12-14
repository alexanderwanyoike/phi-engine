import phi::material::hooks::{Surface, SurfaceInput, Vertex};
import phi::view::{pixel_offset, clip};

struct Params { width: f32 }
@group(3) @binding(10) var<uniform> params: Params;

fn vertex(input: Vertex) -> Vertex {
    var out = input;
    let n = clip(input.position + input.smooth_normal) - input.clip;
    let direction = normalize(n.xy * input.clip.w - input.clip.xy * n.w);
    out.clip = pixel_offset(input.clip, vec2<f32>(direction.x, -direction.y), params.width);
    return out;
}
fn surface(input: SurfaceInput) -> Surface {
    var out = input.surface;
    out.albedo = vec4<f32>(0.,0.,0.,1.);
    out.emissive = vec3<f32>(0.01,0.02,0.035);
    return out;
}
