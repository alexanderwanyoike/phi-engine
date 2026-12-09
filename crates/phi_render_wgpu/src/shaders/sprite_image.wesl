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
    let half_texel = 0.5 / vec2<f32>(textureDimensions(image_texture));
    let center = (in.uv_rect.xy + in.uv_rect.zw) * 0.5;
    let extent = max((in.uv_rect.zw - in.uv_rect.xy) * 0.5 - half_texel, vec2<f32>(0.0));
    let uv = clamp(in.image_uv, center - extent, center + extent);
    let sheet_region = any(in.uv_rect.xy != vec2<f32>(0.0)) || any(in.uv_rect.zw != vec2<f32>(1.0));
    // Atlas mip levels may contain pixels from adjoining frames.
    let dx = select(dpdx(in.image_uv), vec2<f32>(0.0), sheet_region);
    let dy = select(dpdy(in.image_uv), vec2<f32>(0.0), sheet_region);
    let pixel = textureSampleGrad(image_texture, image_sampler, uv, dx, dy);
    let tinted = pixel * in.color;
    return scene_color(tinted.rgb * in.emissive, tinted.a, in.clip_pos.xy);
}
