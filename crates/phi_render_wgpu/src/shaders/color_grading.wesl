struct PostProcessUniform {
    bloom_intensity: f32,
    exposure: f32,
    saturation: f32,
    vibrance: f32,
    contrast: f32,
    bloom_enabled: u32,
    grade_in_scene: u32,
    _pad: u32,
    target_size: vec2<f32>,
    vignette: f32,
    _pad_tail: u32,
};

// ACES filmic curve, Narkowicz approximation.
fn aces_tonemap(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn apply_color_grading(color_in: vec3<f32>, pp: PostProcessUniform) -> vec3<f32> {
    var col = color_in;

    // 1. Vibrance (smart saturation boost that favors less-saturated hues)
    let luma = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
    let max_c = max(col.r, max(col.g, col.b));
    let min_c = min(col.r, min(col.g, col.b));
    let sat_amount = max_c - min_c;
    let vib_boost = pp.vibrance * (1.0 - sat_amount);
    col = mix(vec3<f32>(luma), col, 1.0 + vib_boost);

    // 2. Global saturation
    let luma2 = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
    col = mix(vec3<f32>(luma2), col, pp.saturation);

    // 3. Contrast around mid-gray
    col = (col - vec3<f32>(0.5)) * pp.contrast + vec3<f32>(0.5);

    return clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));
}

fn grade_display_color(ldr: vec3<f32>, uv: vec2<f32>, pp: PostProcessUniform) -> vec3<f32> {
    let centered = uv * 2.0 - vec2<f32>(1.0);
    let vignette = 1.0 - dot(centered, centered) * pp.vignette;
    return apply_color_grading(ldr, pp) * clamp(vignette, 0.0, 1.0);
}

fn tone_and_grade(hdr: vec3<f32>, uv: vec2<f32>, pp: PostProcessUniform) -> vec3<f32> {
    return grade_display_color(aces_tonemap(hdr * pp.exposure), uv, pp);
}
