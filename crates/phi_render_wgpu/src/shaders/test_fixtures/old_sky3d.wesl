// Test fixture: the sky of the 3D view before the sky hook. The exact sky test compares its
// bytes with the gradient hook.
import super::super::scene_color::scene_color;

struct SkyUniform {
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    horizon_glow: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> sky: SkyUniform;

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VertexOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );
    let p = positions[idx];
    var out: VertexOut;
    out.pos = vec4<f32>(p, 0.9999, 1.0);
    out.uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    // Rich stylized horizon-to-zenith atmospheric gradient
    let h = clamp(1.0 - in.uv.y, 0.0, 1.0);
    let curve = pow(h, 0.65);
    var col = mix(sky.horizon.rgb, sky.zenith.rgb, curve);

    let band = exp(-abs(in.uv.y - 0.52) * 7.5);
    col += sky.horizon_glow.rgb * band;
    return scene_color(col, 1.0, in.pos.xy);
}
