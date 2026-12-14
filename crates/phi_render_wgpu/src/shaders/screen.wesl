struct ScreenInput {
    uv: vec2<f32>,
    pixel: vec2<f32>,
    size: vec2<f32>,
    color: vec4<f32>,
    time: f32,
}

struct Frame {
    scene_size: vec2<f32>,
    near: f32,
    far: f32,
    time: f32,
    depth: u32,
    normals: u32,
    padding: u32,
}

@group(0) @binding(0) var image: texture_2d<f32>;
@if(full_level)
@group(0) @binding(1) var depths: texture_depth_2d;
// The GLSL backend cannot load a depth sampler without a comparison.
@if(!full_level)
@group(0) @binding(1) var depths: texture_2d<f32>;
@if(!full_level)
@group(0) @binding(4) var nearest_depth: sampler;
@group(0) @binding(2) var normals: texture_2d<f32>;
@group(0) @binding(3) var<uniform> frame: Frame;

fn image_size() -> vec2<f32> {
    return vec2<f32>(textureDimensions(image));
}

fn scene_pixel(pixel: vec2<f32>) -> vec2<i32> {
    let p = pixel * frame.scene_size / image_size();
    return vec2<i32>(clamp(p, vec2<f32>(0.), frame.scene_size - 1.));
}

fn color_at(pixel: vec2<f32>) -> vec4<f32> {
    return textureLoad(image, vec2<i32>(clamp(pixel, vec2<f32>(0.), image_size() - 1.)), 0);
}

fn has_depth() -> bool { return frame.depth != 0u; }
fn has_normals() -> bool { return frame.normals != 0u; }

fn depth_at(pixel: vec2<f32>) -> f32 {
    if !has_depth() { return frame.far; }
    @if(full_level)
    let z = textureLoad(depths, scene_pixel(pixel), 0);
    @if(!full_level)
    let z = textureSampleLevel(depths, nearest_depth, pixel / image_size(), 0.).r;
    return frame.near * frame.far / mix(frame.far, frame.near, z);
}

fn normal_at(pixel: vec2<f32>) -> vec3<f32> {
    if !has_normals() { return vec3<f32>(0.); }
    return textureLoad(normals, scene_pixel(pixel), 0).xyz * 2. - 1.;
}
