import super::mesh_vertex::{MeshVertexIn, mesh_world, skin_in};

@group(0) @binding(0) var<uniform> clip_from_world: mat4x4<f32>;

@vertex
fn vs_main(
    v: MeshVertexIn,
    @location(2) model_0: vec4<f32>,
    @location(3) model_1: vec4<f32>,
    @location(4) model_2: vec4<f32>,
    @location(5) model_3: vec4<f32>,
) -> @builtin(position) vec4<f32> {
    let model = mat4x4<f32>(model_0, model_1, model_2, model_3);
    let world = mesh_world(v.position, v.normal, model, skin_in(v));
    return clip_from_world * vec4<f32>(world.position, 1.0);
}
