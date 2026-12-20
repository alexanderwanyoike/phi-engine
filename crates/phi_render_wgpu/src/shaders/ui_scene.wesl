// Adds the emissive part of interface text to the scene before bloom. The emissive picture
// holds the text colour times its coverage, and the blend state adds or subtracts it.

@group(0) @binding(0)
var emissive_picture: texture_2d<f32>;

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) @interpolate(flat) factor: f32,
};

// One triangle that covers the screen, because an outline or an overhang of a glyph can draw
// outside the layout rectangle of its text.
@vertex
fn vs_main(@builtin(vertex_index) index: u32, @location(0) factor: f32) -> VertexOut {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var out: VertexOut;
    out.clip_pos = vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
    out.factor = factor;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    // The alpha of the picture is not the coverage, so only the colour is used.
    let text = textureLoad(emissive_picture, vec2<i32>(floor(in.clip_pos.xy)), 0);
    return vec4<f32>(text.rgb * in.factor, 0.0);
}
