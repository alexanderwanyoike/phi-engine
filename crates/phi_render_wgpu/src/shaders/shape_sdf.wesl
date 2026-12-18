// The signed distance from each `Shape2D` in a quad from -1 to 1, negative inside. Sprites and
// particles use it.
fn shape_distance(p: vec2<f32>, shape: i32) -> f32 {
    if (shape == 0) {
        // Rounded Quad
        return sd_rounded_box(p, vec2<f32>(0.82, 0.82), 0.16);
    } else if (shape == 1) {
        // Circle / Glowing Orb
        return length(p) - 0.82;
    } else if (shape == 2) {
        // Neon Ring
        return abs(length(p) - 0.68) - 0.11;
    } else if (shape == 3) {
        // Diamond / Crystal
        return (abs(p.x) + abs(p.y)) * 0.7071 - 0.58;
    } else {
        // Triangle / Ship Chevron
        return sd_equilateral_triangle(p * 1.05);
    }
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
