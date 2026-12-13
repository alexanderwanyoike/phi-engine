struct ScreenInput {
    uv: vec2<f32>,
    pixel: vec2<f32>,
    size: vec2<f32>,
    color: vec4<f32>,
    time: f32,
}

struct Frame {
    size: vec2<f32>,
    near: f32,
    far: f32,
    time: f32,
    depth: u32,
    normals: u32,
    padding: u32,
}

@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var depths: texture_depth_2d;
@group(0) @binding(2) var normals: texture_2d<f32>;
@group(0) @binding(3) var<uniform> frame: Frame;

fn coordinates(pixel: vec2<f32>) -> vec2<i32> {
    return vec2<i32>(clamp(pixel, vec2<f32>(0.), frame.size - 1.));
}

fn color_at(pixel: vec2<f32>) -> vec4<f32> {
    return textureLoad(image, coordinates(pixel), 0);
}

fn has_depth() -> bool { return frame.depth != 0u; }
fn has_normals() -> bool { return frame.normals != 0u; }

fn depth_at(pixel: vec2<f32>) -> f32 {
    if !has_depth() { return frame.far; }
    let z = textureLoad(depths, coordinates(pixel), 0);
    return frame.near * frame.far / mix(frame.far, frame.near, z);
}

fn normal_at(pixel: vec2<f32>) -> vec3<f32> {
    if !has_normals() { return vec3<f32>(0.); }
    return textureLoad(normals, coordinates(pixel), 0).xyz * 2. - 1.;
}
