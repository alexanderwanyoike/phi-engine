import super::sun_shadow_uniform::SunShadowUniform;

@group(2) @binding(0) var<uniform> sun_shadow: SunShadowUniform;
@group(2) @binding(1) var shadow_atlas: texture_depth_2d;
@group(2) @binding(2) var shadow_compare: sampler_comparison;

fn sample_shadow(pixel: vec2<f32>, depth: f32) -> f32 {
    // A comparison tap must not read across a slot boundary, even at the edge.
    let first = sun_shadow.atlas.xy + vec2(0.5);
    let last = sun_shadow.atlas.xy + vec2(sun_shadow.atlas.z - 0.5);
    let uv = clamp(pixel, first, last) * sun_shadow.atlas.w;
    return textureSampleCompareLevel(shadow_atlas, shadow_compare, uv, depth);
}

// Bevy 0.18.1, shadow_sampling.wgsl (MIT or Apache-2.0). The Castano filter
// packs three weights on each axis into nine bilinear comparison taps.
fn gaussian_shadow(pixel: vec2<f32>, depth: f32) -> f32 {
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
        w0.x * sample_shadow(base + vec2(p0.x, p0.y), depth) +
        w1 * sample_shadow(base + vec2(p1.x, p0.y), depth) +
        w2.x * sample_shadow(base + vec2(p2.x, p0.y), depth);
    let row1 =
        w0.x * sample_shadow(base + vec2(p0.x, p1.y), depth) +
        w1 * sample_shadow(base + p1, depth) +
        w2.x * sample_shadow(base + vec2(p2.x, p1.y), depth);
    let row2 =
        w0.x * sample_shadow(base + vec2(p0.x, p2.y), depth) +
        w1 * sample_shadow(base + vec2(p1.x, p2.y), depth) +
        w2.x * sample_shadow(base + p2, depth);
    return (w0.y * row0 + w1 * row1 + w2.y * row2) * (1.0 / 144.0);
}

fn sun_visibility(world: vec3<f32>, normal: vec3<f32>, to_sun: vec3<f32>) -> f32 {
    let quality = sun_shadow.bias_quality.z;
    if quality == 0.0 {
        return 1.0;
    }
    // Bevy 0.18.1, shadows.wgsl (MIT or Apache-2.0). Scale normal bias
    // by the world size of a texel so the offset follows the projection.
    let offset = normal * sun_shadow.bias_quality.x + to_sun * sun_shadow.bias_quality.y;
    let clip = (sun_shadow.clip_from_world * vec4(world + offset, 1.0)).xyz;
    let uv = clip.xy * vec2(0.5, -0.5) + vec2(0.5);
    if any(uv < vec2(0.0)) || any(uv > vec2(1.0)) || clip.z < 0.0 || clip.z > 1.0 {
        return 1.0;
    }
    let pixel = sun_shadow.atlas.xy + uv * sun_shadow.atlas.z;
    if quality == 1.0 {
        return sample_shadow(pixel, clip.z);
    }
    return gaussian_shadow(pixel, clip.z);
}
