import super::scene_color::scene_color;

struct CameraUniform {
    view_pos: vec2<f32>,
    half_size: vec2<f32>,
    time: f32,
    show_grid: f32,
    _pad1: f32,
    _pad2: f32,
    clear_color: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> cam: CameraUniform;

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VertexOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let p = positions[idx];
    var out: VertexOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.ndc = p;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    @if(!full_level)
    if (cam.show_grid < 0.5) {
        return scene_color(cam.clear_color.rgb, 1.0, in.pos.xy);
    }

    let world_pos = cam.view_pos + in.ndc * cam.half_size;

    // Deep atmospheric indigo-violet backdrop with subtle radial depth
    let dist_from_center = length(in.ndc * vec2<f32>(1.0, 0.85));
    let bg_center = vec3<f32>(0.032, 0.038, 0.088);
    let bg_edge = vec3<f32>(0.008, 0.010, 0.026);
    var col = mix(bg_center, bg_edge, clamp(dist_from_center * 0.82, 0.0, 1.0));

    // Subtle world-space neon grid (1-unit minor, 4-unit major)
    let minor_uv = abs(fract(world_pos - 0.5) - 0.5) / fwidth(world_pos);
    let minor_line = 1.0 - min(min(minor_uv.x, minor_uv.y), 1.0);

    let major_pos = world_pos * 0.25;
    let major_uv = abs(fract(major_pos - 0.5) - 0.5) / fwidth(major_pos);
    let major_line = 1.0 - min(min(major_uv.x, major_uv.y), 1.0);

    // Subtle breathing pulse along major lines
    let pulse = 0.85 + 0.15 * sin(cam.time * 1.4 + length(world_pos) * 0.18);
    col += vec3<f32>(0.05, 0.14, 0.28) * minor_line * 0.22;
    col += vec3<f32>(0.10, 0.36, 0.62) * major_line * 0.42 * pulse;

    // Soft arena boundary glow ring at radius 18
    let arena_dist = abs(length(world_pos) - 18.0);
    let arena_line = exp(-arena_dist * 3.8);
    col += vec3<f32>(0.25, 0.85, 1.35) * arena_line * 0.75;

    return scene_color(col, 1.0, in.pos.xy);
}
