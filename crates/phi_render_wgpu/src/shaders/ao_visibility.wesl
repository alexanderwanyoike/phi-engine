// Adapted from Bevy 0.18.1 (MIT or Apache-2.0), bevy_pbr/src/ssao/ssao.wgsl.
// Based on Intel XeGTAO 1.30 (MIT), see THIRD_PARTY.md.
// Copyright (C) 2016-2021, Intel Corporation. See XeGTAO-LICENSE.txt.
// Visibility bitmask paper: https://arxiv.org/abs/2301.11376.
import super::ao_view::AoView;
@group(0) @binding(0) var depths: texture_2d<f32>;
@group(0) @binding(1) var normals: texture_2d<f32>;
@group(0) @binding(2) var visibility: texture_storage_2d<r32float, write>;
@group(0) @binding(3) var edges: texture_storage_2d<r32uint, write>;
@group(0) @binding(4) var<uniform> camera: AoView;

const PI = 3.14159265359;
const RADIUS = 0.5 * 1.457;

fn depth_at(p: vec2<i32>, mip: i32) -> f32 {
    let extent = vec2<i32>((camera.viewport + (1u << u32(mip)) - 1u) >> vec2<u32>(u32(mip)));
    return textureLoad(depths, clamp(p, vec2<i32>(0), extent - 1), mip).r;
}

fn hilbert_index(pixel: vec2<u32>) -> u32 {
    var p = pixel % 64u;
    var index = 0u;
    for (var i = 0u; i < 6u; i += 1u) {
        let level = 32u >> i;
        let rx = select(0u, 1u, (p.x & level) != 0u);
        let ry = select(0u, 1u, (p.y & level) != 0u);
        index += level * level * ((3u * rx) ^ ry);
        if ry == 0u {
            if rx == 1u { p = vec2<u32>(63u) - p; }
            p = p.yx;
        }
    }
    return index;
}

fn load_noise(p: vec2<u32>) -> vec2<f32> {
    return fract(0.5 + f32(hilbert_index(p)) * vec2<f32>(0.75487766624669276005, 0.5698402909980532659114));
}

fn edge_weights(p: vec2<i32>, d: f32) -> vec4<f32> {
    let diff = vec4<f32>(depth_at(p + vec2<i32>(-1, 0), 0), depth_at(p + vec2<i32>(1, 0), 0),
        depth_at(p + vec2<i32>(0, -1), 0), depth_at(p + vec2<i32>(0, 1), 0)) - d;
    let slope = vec2<f32>(diff.y - diff.x, diff.w - diff.z) * 0.5;
    let adjusted = diff + vec4<f32>(slope.x, -slope.x, slope.y, -slope.y);
    return saturate(1.25 - min(abs(diff), abs(adjusted)) / max(d * 0.011, 0.00001));
}

fn reconstruct(depth: f32, uv: vec2<f32>) -> vec3<f32> {
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    return vec3<f32>(ndc.x * depth / camera.projection_x, ndc.y * depth / camera.projection_y, -depth);
}

fn sample_position(uv: vec2<f32>, mip: i32) -> vec3<f32> {
    let size = vec2<f32>(camera.viewport);
    let clamped = clamp(uv, 0.5 / size, 1.0 - 0.5 / size);
    let p = vec2<i32>(clamped * size) >> vec2<u32>(u32(mip));
    let sample_uv = select(clamped, (vec2<f32>(p) + 0.5) / size, mip == 0);
    return reconstruct(depth_at(p, mip), sample_uv);
}

fn update_sectors(min_horizon: f32, max_horizon: f32, count: f32, mask: u32) -> u32 {
    let start = u32(min_horizon * count);
    let width = u32(ceil(max(0.0, max_horizon - min_horizon) * count));
    return insertBits(mask, 0xffffffffu, start, min(width, u32(count) - start));
}

fn process_sample(delta: vec3<f32>, normal: vec3<f32>, view_vec: vec3<f32>, direction: f32,
    n: vec2<f32>, count: f32, bitmask: ptr<function, u32>) {
    let distance = length(delta);
    // A sample on the receiver plane cannot occlude it. Allow for quantized normals and depth.
    if distance > RADIUS || dot(normal, delta) <= max(0.002, distance * 0.01) { return; }
    let back_face = delta - view_vec * 0.25;
    var horizons = vec2<f32>(
        acos(clamp(dot(normalize(delta), view_vec), -1.0, 1.0)),
        acos(clamp(dot(normalize(back_face), view_vec), -1.0, 1.0)));
    horizons = saturate(fma(vec2<f32>(direction), -horizons / PI, n));
    horizons = select(horizons.xy, horizons.yx, direction >= 0.0);
    *bitmask = update_sectors(horizons.x, horizons.y, count, *bitmask);
}

@compute @workgroup_size(8, 8)
fn ssao(@builtin(global_invocation_id) id: vec3<u32>) {
    if any(id.xy >= camera.viewport) { return; }
    let p = vec2<i32>(id.xy);
    let uv = (vec2<f32>(p) + 0.5) / vec2<f32>(camera.viewport);
    let depth = depth_at(p, 0);
    textureStore(edges, p, vec4<u32>(pack4x8unorm(edge_weights(p, depth)), 0u, 0u, 0u));
    if depth >= camera.far_depth * 0.9999 {
        textureStore(visibility, p, vec4<f32>(1.0, 0.0, 0.0, 0.0));
        return;
    }
    let position = reconstruct(depth, uv);
    let world_normal = textureLoad(normals, p, 0).xyz * 2.0 - 1.0;
    let normal = normalize((camera.view * vec4<f32>(world_normal, 0.0)).xyz);
    let view_vec = normalize(-position);
    let noise = load_noise(id.xy);
    let sample_scale = 0.5 * RADIUS * vec2<f32>(camera.projection_x, camera.projection_y) / depth;
    let count = f32(camera.samples * 2u);
    var occluded = 0u;
    for (var slice = 0u; slice < 9u; slice += 1u) {
        if slice >= camera.slices { break; }
        let phi = PI * (f32(slice) + noise.x) / f32(camera.slices);
        let omega = vec2<f32>(cos(phi), sin(phi));
        let direction = vec3<f32>(omega, 0.0);
        let orthographic = direction - dot(direction, view_vec) * view_vec;
        let axis = normalize(cross(direction, view_vec));
        let projected = normal - axis * dot(normal, axis);
        let cos_norm = saturate(dot(projected, view_vec) / max(length(projected), 0.00001));
        let n = vec2<f32>(0.5 - sign(dot(orthographic, projected)) * acos(cos_norm) / PI);
        var mask = 0u;
        for (var step = 0u; step < 3u; step += 1u) {
            if step >= camera.samples { break; }
            let jitter = fract(noise.y + f32(slice + step * camera.samples) * 0.6180339887498948);
            let s = (f32(step) + jitter) / f32(camera.samples);
            let offset = s * s * omega * vec2<f32>(1.0, -1.0) * sample_scale;
            let mip = i32(clamp(log2(max(length(offset * vec2<f32>(camera.viewport)), 1.0)) - 3.3, 0.0, 4.0));
            process_sample(sample_position(uv + offset, mip) - position, normal, view_vec, -1.0, n, count, &mask);
            process_sample(sample_position(uv - offset, mip) - position, normal, view_vec, 1.0, n, count, &mask);
        }
        occluded += countOneBits(mask);
    }
    let result = clamp(1.0 - f32(occluded) / (f32(camera.slices) * count), 0.03, 1.0);
    textureStore(visibility, p, vec4<f32>(result, 0.0, 0.0, 0.0));
}
