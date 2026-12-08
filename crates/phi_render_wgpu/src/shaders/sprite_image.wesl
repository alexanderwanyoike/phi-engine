import super::sprite_geometry::{InstanceIn, VertexOut, sprite_vertex};
import super::scene_color::scene_color;

@if(full_level)
@group(1) @binding(0)
var image_texture: texture_2d<f32>;
@if(!full_level)
@group(2) @binding(0)
var image_texture: texture_2d<f32>;

@if(full_level)
@group(1) @binding(1)
var image_sampler: sampler;
@if(!full_level)
@group(2) @binding(1)
var image_sampler: sampler;

@vertex
fn vs_main(@builtin(vertex_index) vidx: u32, inst: InstanceIn) -> VertexOut {
    return sprite_vertex(vidx, inst);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let pixel = textureSample(image_texture, image_sampler, in.image_uv);
    let tinted = pixel * in.color;
    return scene_color(tinted.rgb * in.emissive, tinted.a, in.clip_pos.xy);
}
