// Adapted from Bevy 0.18.1 (MIT or Apache-2.0), bevy_pbr/src/ssao/spatial_denoise.wgsl.
// Based on Intel XeGTAO 1.30 (MIT), see THIRD_PARTY.md.
// Copyright (C) 2016-2021, Intel Corporation. See XeGTAO-LICENSE.txt.
@group(0) @binding(0) var noisy: texture_2d<f32>;
@group(0) @binding(1) var depth_edges: texture_2d<u32>;
@group(0) @binding(2) var output: texture_storage_2d<r32float, write>;

fn clamped(p: vec2<i32>) -> vec2<i32> {
    return clamp(p, vec2<i32>(0), vec2<i32>(textureDimensions(noisy)) - 1);
}
fn edges(p: vec2<i32>) -> vec4<f32> {
    return unpack4x8unorm(textureLoad(depth_edges, clamped(p), 0).r);
}
fn visibility(p: vec2<i32>) -> f32 {
    return textureLoad(noisy, clamped(p), 0).r;
}

@compute @workgroup_size(8, 8)
fn denoise(@builtin(global_invocation_id) id: vec3<u32>) {
    if any(id.xy >= textureDimensions(noisy)) { return; }
    let p = vec2<i32>(id.xy);
    let left = vec2<i32>(-1, 0);
    let right = vec2<i32>(1, 0);
    let top = vec2<i32>(0, -1);
    let bottom = vec2<i32>(0, 1);
    let le = edges(p + left);
    let re = edges(p + right);
    let te = edges(p + top);
    let be = edges(p + bottom);
    let center = edges(p) * vec4<f32>(le.y, re.x, te.w, be.z);
    let corners = 0.425 * vec4<f32>(
        center.z * te.x + center.x * le.z,
        center.z * te.y + center.y * re.z,
        center.w * be.x + center.x * le.w,
        center.w * be.y + center.y * re.w);
    let weights = vec4<f32>(1.0);
    let sum = 1.2 * visibility(p) + dot(center, vec4<f32>(
        visibility(p + left), visibility(p + right), visibility(p + top), visibility(p + bottom)))
        + dot(corners, vec4<f32>(visibility(p + top + left), visibility(p + top + right),
        visibility(p + bottom + left), visibility(p + bottom + right)));
    textureStore(output, p, vec4<f32>(sum / (1.2 + dot(center + corners, weights)), 0.0, 0.0, 0.0));
}
