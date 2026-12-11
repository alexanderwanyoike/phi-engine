import super::super::mesh_vertex::{MeshVertexIn, mesh_world, skin_in, decode_smooth_normal};
import super::hooks::Vertex;
import super::builtin_hooks::hook_vertex;

fn material_vertex(v: MeshVertexIn, model: mat4x4<f32>, clip_from_world: mat4x4<f32>) -> Vertex {
    let world = mesh_world(v.position, v.normal, decode_smooth_normal(v.uv_smooth_normal.zw), model, skin_in(v));
    return hook_vertex(Vertex(
        world.position,
        world.normal,
        world.smooth_normal,
        v.uv_smooth_normal.xy,
        v.color,
        clip_from_world * vec4<f32>(world.position, 1.0),
    ));
}
