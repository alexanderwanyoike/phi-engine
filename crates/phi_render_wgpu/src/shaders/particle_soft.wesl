import super::particle_look::draw;

// The depth of the opaque scene: the AO prepass depth on Full, and the scene depth on
// Standard. With no soft edges, a 1 by 1 depth texture binds.
@if(full_level)
@group(3) @binding(1) var scene_depth: texture_depth_2d;
// The GLSL backend cannot load a depth texture with no comparison sampler.
@if(!full_level)
@group(3) @binding(1) var scene_depth: texture_2d<f32>;
@if(!full_level)
@group(3) @binding(2) var nearest_depth: sampler;

// The view distance of a depth value. Phi uses a perspective projection with depth 0 at the
// near plane, so the depth is not linear in the distance.
fn view_distance(z: f32) -> f32 {
    let near = draw.soft.y;
    let far = draw.soft.z;
    return near * far / mix(far, near, z);
}

// The proximity fade of Godot 4 `BaseMaterial3D`: the alpha goes from 0 at the opaque surface
// behind the pixel to 1 at `soft_distance` in front of it. Godot uses a smoothstep, and Phi
// uses a linear fade, as the HLDD gives it.
fn soft_fade(frag: vec4<f32>) -> f32 {
    if (draw.soft.x <= 0.0) {
        return 1.0;
    }
    @if(full_level)
    let z = textureLoad(scene_depth, vec2<i32>(frag.xy), 0);
    @if(!full_level)
    let z = textureSampleLevel(
        scene_depth,
        nearest_depth,
        frag.xy / vec2<f32>(textureDimensions(scene_depth)),
        0.0,
    ).r;
    return clamp((view_distance(z) - view_distance(frag.z)) / draw.soft.x, 0.0, 1.0);
}
