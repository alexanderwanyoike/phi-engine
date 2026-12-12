import super::super::mesh_vertex::MeshVertexIn;
@if(shadow_depth)
import super::vertex::material_vertex;
@if(!shadow_depth)
import super::mesh::{InstanceIn, VertexOut, mesh_vertex};
@if(!shadow_depth)
import super::surface::{base_color_texture, base_color_sampler, material_uv, alpha, face_normal};

@if(shadow_depth)
@group(0) @binding(0) var<uniform> clip_from_world: mat4x4<f32>;

@if(shadow_depth)
@vertex
fn vs_main(
    v: MeshVertexIn,
    @location(2) model_0: vec4<f32>,
    @location(3) model_1: vec4<f32>,
    @location(4) model_2: vec4<f32>,
    @location(5) model_3: vec4<f32>,
) -> @builtin(position) vec4<f32> {
    let model = mat4x4<f32>(model_0, model_1, model_2, model_3);
    return material_vertex(v, model, clip_from_world).clip;
}

@if(!shadow_depth)
@vertex
fn vs_main(v: MeshVertexIn, inst: InstanceIn) -> VertexOut {
    return mesh_vertex(v, inst);
}

@if(!shadow_depth)
@fragment
fn fs_ao_prepass(in: VertexOut, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    let base_alpha = in.albedo.a * textureSample(base_color_texture, base_color_sampler, material_uv(in)).a;
    return vec4<f32>(face_normal(in, front_facing) * 0.5 + 0.5, alpha(in, base_alpha));
}
