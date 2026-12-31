// Puts the picture of the reduced texts of one layer on the target at the size of the text. Glyphon
// blends the texts over a transparent picture, so the colour of the picture is already multiplied
// by its alpha.

struct Placement {
    // The part of the picture that the target shows.
    shown: vec2<f32>,
    _pad: vec2<f32>,
};

@group(0) @binding(0)
var picture: texture_2d<f32>;

@group(0) @binding(1)
var smooth_sampler: sampler;

@group(0) @binding(2)
var<uniform> placement: Placement;

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

// One triangle that covers the target.
@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOut {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var out: VertexOut;
    out.clip_pos = vec4<f32>(corner.x * 2.0 - 1.0, 1.0 - corner.y * 2.0, 0.0, 1.0);
    out.uv = corner * placement.shown;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    return textureSampleLevel(picture, smooth_sampler, in.uv, 0.0);
}
