// Adds the emissive part of interface text to the scene before bloom. The colour of the
// emissive picture is the part that the text adds to the scene with alpha blending, and the
// blend state adds or subtracts it.

@group(0) @binding(0)
var emissive_picture: texture_2d<f32>;

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) @interpolate(flat) factor: f32,
};

// One triangle that covers the target. The scissor rectangle of the emissive value keeps the
// draw to the part where its texts can draw.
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
    let text = textureLoad(emissive_picture, vec2<i32>(floor(in.clip_pos.xy)), 0);
    return vec4<f32>(text.rgb * in.factor, 0.0);
}

// Clears the emissive picture inside the scissor rectangle of one emissive value.
@fragment
fn fs_clear() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0);
}
