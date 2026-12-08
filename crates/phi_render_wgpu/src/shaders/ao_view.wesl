struct AoView {
    inverse_projection: mat4x4<f32>,
    view: mat4x4<f32>,
    viewport: vec2<u32>,
    projection_x: f32,
    projection_y: f32,
    slices: u32,
    samples: u32,
    far_depth: f32,
    padding: u32,
}
