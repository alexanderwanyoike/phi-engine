// Interface shapes in physical pixels, drawn with signed distance functions.
// The distance functions follow Inigo Quilez, https://iquilezles.org/articles/distfunctions2d/

const KIND_RECT: u32 = 0u;
const KIND_OUTLINE: u32 = 1u;
const KIND_CIRCLE: u32 = 2u;
const KIND_DIAMOND: u32 = 3u;
const KIND_TRIANGLE: u32 = 4u;
const KIND_CHECK: u32 = 5u;
const KIND_ARROW_LEFT: u32 = 6u;
const KIND_ARROW_RIGHT: u32 = 7u;

// One pixel on each side of the rect, so the soft edge of a shape is not cut.
const EDGE_MARGIN: f32 = 1.0;

struct Screen {
    size: vec2<f32>,
    _pad: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> screen: Screen;

struct ShapeIn {
    @location(0) rect: vec4<f32>,  // x, y, width, height in pixels from the top-left corner
    @location(1) color: vec4<f32>, // linear r, g, b, a
    @location(2) kind: u32,
    @location(3) corner_radius: f32,
    @location(4) outline_width: f32,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) local: vec2<f32>, // pixels from the centre of the rect
    @location(1) color: vec4<f32>,
    @location(2) @interpolate(flat) half_size: vec2<f32>,
    @location(3) @interpolate(flat) kind: u32,
    @location(4) @interpolate(flat) corner_radius: f32,
    @location(5) @interpolate(flat) outline_width: f32,
};

@vertex
fn vs_main(@builtin(vertex_index) vidx: u32, shape: ShapeIn) -> VertexOut {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0),
    );
    let half_size = shape.rect.zw * 0.5;
    let centre = shape.rect.xy + half_size;
    let local = (quad[vidx] * 2.0 - 1.0) * (half_size + EDGE_MARGIN);
    let pixel = centre + local;

    var out: VertexOut;
    out.clip_pos = vec4<f32>(
        pixel.x / screen.size.x * 2.0 - 1.0,
        1.0 - pixel.y / screen.size.y * 2.0,
        0.0,
        1.0,
    );
    out.local = local;
    out.color = shape.color;
    out.half_size = half_size;
    out.kind = shape.kind;
    out.corner_radius = shape.corner_radius;
    out.outline_width = shape.outline_width;
    return out;
}

fn sd_round_rect(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let r = clamp(radius, 0.0, min(half_size.x, half_size.y));
    let q = abs(p) - half_size + r;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// The outer edge keeps the corner radius, and the inner edge follows it at the outline width.
fn sd_outline(p: vec2<f32>, half_size: vec2<f32>, radius: f32, width: f32) -> f32 {
    let outer = sd_round_rect(p, half_size, radius);
    let inner = sd_round_rect(p, half_size - width, max(radius - width, 0.0));
    return max(outer, -inner);
}

fn sd_rhombus(p_in: vec2<f32>, b: vec2<f32>) -> f32 {
    let p = abs(p_in);
    let c = b - 2.0 * p;
    let h = clamp((c.x * b.x - c.y * b.y) / dot(b, b), -1.0, 1.0);
    let d = length(p - 0.5 * b * vec2<f32>(1.0 - h, 1.0 + h));
    return d * sign(p.x * b.y + p.y * b.x - b.x * b.y);
}

fn sd_triangle(p: vec2<f32>, p0: vec2<f32>, p1: vec2<f32>, p2: vec2<f32>) -> f32 {
    let e0 = p1 - p0;
    let e1 = p2 - p1;
    let e2 = p0 - p2;
    let v0 = p - p0;
    let v1 = p - p1;
    let v2 = p - p2;
    let pq0 = v0 - e0 * clamp(dot(v0, e0) / dot(e0, e0), 0.0, 1.0);
    let pq1 = v1 - e1 * clamp(dot(v1, e1) / dot(e1, e1), 0.0, 1.0);
    let pq2 = v2 - e2 * clamp(dot(v2, e2) / dot(e2, e2), 0.0, 1.0);
    let s = sign(e0.x * e2.y - e0.y * e2.x);
    let d = min(
        min(
            vec2<f32>(dot(pq0, pq0), s * (v0.x * e0.y - v0.y * e0.x)),
            vec2<f32>(dot(pq1, pq1), s * (v1.x * e1.y - v1.y * e1.x)),
        ),
        vec2<f32>(dot(pq2, pq2), s * (v2.x * e2.y - v2.y * e2.x)),
    );
    return -sqrt(d.x) * sign(d.y);
}

fn sd_segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - ba * h);
}

// A check mark in the square in the middle of the rect. Y goes down the screen.
fn sd_check(p: vec2<f32>, half_size: vec2<f32>) -> f32 {
    let s = min(half_size.x, half_size.y);
    let start = vec2<f32>(-0.6, 0.05) * s;
    let bend = vec2<f32>(-0.2, 0.45) * s;
    let end = vec2<f32>(0.6, -0.45) * s;
    return min(sd_segment(p, start, bend), sd_segment(p, bend, end)) - 0.16 * s;
}

fn shape_distance(in: VertexOut) -> f32 {
    let p = in.local;
    let half_size = in.half_size;
    switch in.kind {
        case KIND_OUTLINE: {
            return sd_outline(p, half_size, in.corner_radius, in.outline_width);
        }
        case KIND_CIRCLE: {
            return length(p) - min(half_size.x, half_size.y);
        }
        case KIND_DIAMOND: {
            return sd_rhombus(p, half_size);
        }
        case KIND_TRIANGLE: {
            let top = vec2<f32>(0.0, -half_size.y);
            let right = vec2<f32>(half_size.x, half_size.y);
            let left = vec2<f32>(-half_size.x, half_size.y);
            return sd_triangle(p, top, right, left);
        }
        case KIND_CHECK: {
            return sd_check(p, half_size);
        }
        case KIND_ARROW_LEFT: {
            let tip = vec2<f32>(-half_size.x, 0.0);
            let bottom = vec2<f32>(half_size.x, half_size.y);
            let top = vec2<f32>(half_size.x, -half_size.y);
            return sd_triangle(p, tip, bottom, top);
        }
        case KIND_ARROW_RIGHT: {
            let tip = vec2<f32>(half_size.x, 0.0);
            let top = vec2<f32>(-half_size.x, -half_size.y);
            let bottom = vec2<f32>(-half_size.x, half_size.y);
            return sd_triangle(p, tip, top, bottom);
        }
        case KIND_RECT, default: {
            return sd_round_rect(p, half_size, in.corner_radius);
        }
    }
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    // The distance is in pixels, so the edge is soft for one pixel at each size.
    let coverage = clamp(0.5 - shape_distance(in), 0.0, 1.0);
    return vec4<f32>(in.color.rgb, in.color.a * coverage);
}
