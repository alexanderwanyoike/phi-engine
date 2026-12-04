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

struct InstanceIn {
    @location(0) pos_rot_z: vec4<f32>,      // x, y, rotation, z
    @location(1) scale_shape_em: vec4<f32>, // scale_x, scale_y, shape_id, emissive
    @location(2) color: vec4<f32>,          // linear r, g, b, a
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) local_uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) shape_id: f32,
    @location(3) emissive: f32,
};

@vertex
fn vs_main(@builtin(vertex_index) vidx: u32, inst: InstanceIn) -> VertexOut {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0,  1.0),
    );
    let local = quad[vidx];
    let scaled = local * inst.scale_shape_em.xy;

    let c = cos(inst.pos_rot_z.z);
    let s = sin(inst.pos_rot_z.z);
    let rotated = vec2<f32>(
        scaled.x * c - scaled.y * s,
        scaled.x * s + scaled.y * c,
    );

    let world = inst.pos_rot_z.xy + rotated;
    let ndc = (world - cam.view_pos) / cam.half_size;

    var out: VertexOut;
    out.clip_pos = vec4<f32>(ndc, 0.0, 1.0);
    out.local_uv = local;
    out.color = inst.color;
    out.shape_id = inst.scale_shape_em.z;
    out.emissive = inst.scale_shape_em.w;
    return out;
}

fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn sd_equilateral_triangle(p_in: vec2<f32>) -> f32 {
    // Ship chevron pointing along +X
    let p = vec2<f32>(p_in.y, -p_in.x);
    let k = 1.7320508;
    var q = p;
    q.x = abs(q.x) - 0.72;
    q.y = q.y + 0.72 / k;
    if (q.x + k * q.y > 0.0) {
        q = vec2<f32>(q.x - k * q.y, -k * q.x - q.y) / 2.0;
    }
    q.x -= clamp(q.x, -1.44, 0.0);
    return -length(q) * sign(q.y);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let p = in.local_uv;
    let shape = i32(round(in.shape_id));

    var d: f32 = 0.0;
    if (shape == 0) {
        // Rounded Quad
        d = sd_rounded_box(p, vec2<f32>(0.82, 0.82), 0.16);
    } else if (shape == 1) {
        // Circle / Glowing Orb
        d = length(p) - 0.82;
    } else if (shape == 2) {
        // Neon Ring
        d = abs(length(p) - 0.68) - 0.11;
    } else if (shape == 3) {
        // Diamond / Crystal
        d = (abs(p.x) + abs(p.y)) * 0.7071 - 0.58;
    } else {
        // Triangle / Ship Chevron
        d = sd_equilateral_triangle(p * 1.05);
    }

    let aa = max(fwidth(d), 0.015);
    let fill_alpha = 1.0 - smoothstep(-aa, aa, d);

    // Subtle soft outer halo that cleanly fades to zero before quad borders (zero clipping seams)
    let quad_edge = max(abs(p.x), abs(p.y));
    let edge_fade = 1.0 - smoothstep(0.70, 0.98, quad_edge);
    let halo = exp(-max(d, 0.0) * 7.5) * 0.28 * edge_fade * clamp(in.emissive - 0.8, 0.0, 2.0);
    let alpha = clamp(fill_alpha + halo, 0.0, 1.0) * in.color.a;
    if (alpha < 0.002) {
        discard;
    }

    // Hot luminous inner core so emissive neon shapes pop like real light tubes
    let inner_core = smoothstep(0.0, -0.38, d);
    let base_rgb = in.color.rgb * in.emissive;
    let hot_core = mix(base_rgb, base_rgb * 1.25 + vec3<f32>(0.35) * max(in.emissive - 1.0, 0.0), inner_core * 0.45);

    // Keep sprite coverage separate from the color on both levels.
    return scene_color(hot_core, alpha, in.clip_pos.xy);
}
