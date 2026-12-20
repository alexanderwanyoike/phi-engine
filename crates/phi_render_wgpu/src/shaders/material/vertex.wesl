import super::super::mesh_vertex::{MeshVertexIn, mesh_world, skin_in, decode_smooth_normal};
import super::hooks::Vertex;
import super::builtin_hooks::hook_vertex;

// The tangent stays outside the hook, so a hook that bends the normal does not turn it, as in Bevy.
struct MaterialVertex {
    vertex: Vertex,
    tangent: vec4<f32>,
};

fn material_vertex(v: MeshVertexIn, model: mat4x4<f32>, clip_from_world: mat4x4<f32>) -> MaterialVertex {
    let world = mesh_world(v.position, v.normal, decode_smooth_normal(v.uv_smooth_normal.zw), v.tangent, model, skin_in(v));
    let vertex = hook_vertex(Vertex(
        world.position,
        world.normal,
        world.smooth_normal,
        v.uv_smooth_normal.xy,
        v.color,
        clip_from_world * vec4<f32>(world.position, 1.0),
    ));
    return MaterialVertex(vertex, world.tangent);
}
