// Test fixture: fs_sky of sky_cube_filter.wesl before the sky hook. The exact sky test compares
// its bytes with the gradient hook.
// Based on Bevy 0.18.1 (MIT or Apache-2.0), light_probe/environment_filter.wgsl and
// render/utils.wgsl. See THIRD_PARTY.md.

struct Face {
    direction: vec4<f32>,
    right: vec4<f32>,
    down: vec4<f32>,
    roughness: f32,
    samples: u32,
    padding: vec2<u32>,
};
struct Sky {
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    glow: vec4<f32>,
    scale: vec4<f32>,
};
@group(0) @binding(0) var<uniform> face: Face;
@group(1) @binding(0) var<uniform> sky: Sky;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOut {
    let vertices = array<vec2<f32>, 3>(vec2<f32>(-1.0,-1.0), vec2<f32>(3.0,-1.0), vec2<f32>(-1.0,3.0));
    let p = vertices[index];
    return VertexOut(vec4<f32>(p, 0.0, 1.0), vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5));
}

fn direction(uv: vec2<f32>) -> vec3<f32> {
    let p = uv * 2.0 - 1.0;
    return normalize(face.direction.xyz + face.right.xyz * p.x + face.down.xyz * p.y);
}

@fragment
fn fs_sky(in: VertexOut) -> @location(0) vec4<f32> {
    let d = direction(in.uv);
    let height = clamp(d.y, 0.0, 1.0);
    let glow = exp(-abs(d.y) * 7.5);
    let color = mix(sky.horizon.rgb, sky.zenith.rgb, pow(height, 0.65)) + sky.glow.rgb * glow;
    return vec4<f32>(max(color, vec3<f32>(0.0)) / sky.scale.x, 1.0);
}
