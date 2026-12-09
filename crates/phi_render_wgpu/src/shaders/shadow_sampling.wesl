import super::shadow_uniform::{CascadeUniform, LocalMapUniform, MAX_CASCADES, MAX_POINT_SHADOWS, MAX_SPOT_SHADOWS, ShadowUniform};

@group(2) @binding(0) var<uniform> shadow_maps: ShadowUniform;
@group(2) @binding(1) var shadow_atlas: texture_depth_2d;
@group(2) @binding(2) var shadow_compare: sampler_comparison;

fn sample_shadow(pixel: vec2<f32>, depth: f32, origin: vec2<f32>, side: f32) -> f32 {
    // A comparison tap must not read across a slot boundary, even at the edge.
    let first = origin + vec2(0.5);
    let last = origin + vec2(side - 0.5);
    let uv = clamp(pixel, first, last) * shadow_maps.inverse_atlas_size;
    return textureSampleCompareLevel(shadow_atlas, shadow_compare, uv, depth);
}

// Bevy 0.18.1, shadow_sampling.wgsl (MIT or Apache-2.0). The Castano filter
// packs three weights on each axis into nine bilinear comparison taps.
fn gaussian_shadow(pixel: vec2<f32>, depth: f32, origin: vec2<f32>, side: f32) -> f32 {
    let centre = floor(pixel + vec2(0.5));
    let fraction = pixel + vec2(0.5) - centre;
    let base = centre - vec2(0.5);
    let w0 = 4.0 - 3.0 * fraction;
    let w1 = 7.0;
    let w2 = 1.0 + 3.0 * fraction;
    let p0 = (3.0 - 2.0 * fraction) / w0 - 2.0;
    let p1 = (3.0 + fraction) / w1;
    let p2 = fraction / w2 + 2.0;

    let row0 =
        w0.x * sample_shadow(base + vec2(p0.x, p0.y), depth, origin, side) +
        w1 * sample_shadow(base + vec2(p1.x, p0.y), depth, origin, side) +
        w2.x * sample_shadow(base + vec2(p2.x, p0.y), depth, origin, side);
    let row1 =
        w0.x * sample_shadow(base + vec2(p0.x, p1.y), depth, origin, side) +
        w1 * sample_shadow(base + p1, depth, origin, side) +
        w2.x * sample_shadow(base + vec2(p2.x, p1.y), depth, origin, side);
    let row2 =
        w0.x * sample_shadow(base + vec2(p0.x, p2.y), depth, origin, side) +
        w1 * sample_shadow(base + vec2(p1.x, p2.y), depth, origin, side) +
        w2.x * sample_shadow(base + p2, depth, origin, side);
    return (w0.y * row0 + w1 * row1 + w2.y * row2) * (1.0 / 144.0);
}

fn cascade_visibility(cascade: CascadeUniform, world: vec3<f32>, normal: vec3<f32>, to_sun: vec3<f32>) -> f32 {
    // Bevy 0.18.1, shadows.wgsl (MIT or Apache-2.0). Scale normal bias
    // by the world size of a texel so the offset follows the projection.
    let offset = normal * cascade.normal_offset + to_sun * shadow_maps.depth_bias;
    let clip = (cascade.clip_from_world * vec4(world + offset, 1.0)).xyz;
    let uv = clip.xy * vec2(0.5, -0.5) + vec2(0.5);
    if any(uv < vec2(0.0)) || any(uv > vec2(1.0)) || clip.z < 0.0 || clip.z > 1.0 {
        return 1.0;
    }
    let pixel = cascade.atlas_origin + uv * cascade.slot_side;
    if shadow_maps.quality == 1u {
        return sample_shadow(pixel, clip.z, cascade.atlas_origin, cascade.slot_side);
    }
    return gaussian_shadow(pixel, clip.z, cascade.atlas_origin, cascade.slot_side);
}

// Bevy 0.18.1, shadows.wgsl (MIT or Apache-2.0). Blend both maps over their shared depth range.
fn sun_visibility(world: vec3<f32>, normal: vec3<f32>, to_sun: vec3<f32>) -> f32 {
    let depth = dot(shadow_maps.camera_depth, vec4(world, 1.0));
    for (var index = 0u; index < MAX_CASCADES; index += 1u) {
        if index >= shadow_maps.cascade_count {
            break;
        }
        let cascade = shadow_maps.cascades[index];
        if depth < cascade.far {
            if depth < cascade.near {
                break;
            }
            let shadow = cascade_visibility(cascade, world, normal, to_sun);
            if index + 1u < shadow_maps.cascade_count {
                let next = shadow_maps.cascades[index + 1u];
                if depth > next.near {
                    let amount = (depth - next.near) / (cascade.far - next.near);
                    return mix(shadow, cascade_visibility(next, world, normal, to_sun), amount);
                }
            }
            return shadow;
        }
    }
    return 1.0;
}


// The largest absolute axis selects the same 90 degree face that contains this position.
fn point_face(delta: vec3<f32>) -> u32 {
    let magnitude = abs(delta);
    if magnitude.x >= magnitude.y && magnitude.x >= magnitude.z {
        return select(1u, 0u, delta.x >= 0.0);
    }
    if magnitude.y >= magnitude.z {
        return select(3u, 2u, delta.y >= 0.0);
    }
    return select(5u, 4u, delta.z >= 0.0);
}

fn point_visibility(light_index: u32, world: vec3<f32>, normal: vec3<f32>, light_position: vec3<f32>) -> f32 {
    for (var index = 0u; index < MAX_POINT_SHADOWS; index += 1u) {
        if index >= shadow_maps.local_count.x {
            break;
        }
        let point = shadow_maps.points[index];
        if point.light_index != light_index {
            continue;
        }
        // Bevy 0.18.1 shadows.wgsl (MIT or Apache-2.0).
        // Scale normal bias by the major-axis distance to match the texel size.
        let delta = world - light_position;
        let magnitude = abs(delta);
        let distance = max(magnitude.x, max(magnitude.y, magnitude.z));
        if distance <= 0.0001 {
            return 1.0;
        }
        let offset = world + normal * point.normal_bias * distance - normalize(delta) * point.depth_bias;
        let face = point.faces[point_face(offset - light_position)];
        return local_map_visibility(face, offset);
    }
    return 1.0;
}


fn local_map_visibility(map: LocalMapUniform, offset: vec3<f32>) -> f32 {
    let homogeneous = map.clip_from_world * vec4(offset, 1.0);
    if homogeneous.w <= 0.0 {
        return 1.0;
    }
    let clip = homogeneous.xyz / homogeneous.w;
    if clip.z < 0.0 || clip.z > 1.0 {
        return 1.0;
    }
    let uv = clip.xy * vec2(0.5, -0.5) + vec2(0.5);
    let pixel = map.atlas_origin + uv * map.slot_side;
    if shadow_maps.quality == 1u {
        return sample_shadow(pixel, clip.z, map.atlas_origin, map.slot_side);
    }
    return gaussian_shadow(pixel, clip.z, map.atlas_origin, map.slot_side);
}

fn spot_visibility(light_index: u32, world: vec3<f32>, normal: vec3<f32>, light_position: vec3<f32>, direction: vec3<f32>) -> f32 {
    for (var index = 0u; index < MAX_SPOT_SHADOWS; index += 1u) {
        if index >= shadow_maps.local_count.y {
            break;
        }
        let spot = shadow_maps.spots[index];
        if spot.light_index != light_index {
            continue;
        }
        // Bevy 0.18.1 shadows.wgsl (MIT or Apache-2.0): bias follows the perspective texel size.
        let delta = world - light_position;
        let distance = dot(delta, direction);
        if distance <= 0.0001 {
            return 1.0;
        }
        let offset = world + normal * spot.normal_bias * distance - normalize(delta) * spot.depth_bias;
        return local_map_visibility(spot.map, offset);
    }
    return 1.0;
}
