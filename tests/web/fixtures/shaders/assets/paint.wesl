import phi::material::hooks::{Surface, SurfaceInput, Vertex};

struct Params { red: f32 }
@group(3) @binding(10) var<uniform> params: Params;

fn vertex(v: Vertex) -> Vertex { return v; }

fn surface(s: SurfaceInput) -> Surface {
    var out = s.surface;
    out.albedo = vec4<f32>(0.,0.,0.,1.);
    out.emissive = vec3<f32>(params.red,0.,0.);
    return out;
}
