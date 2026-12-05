struct CameraUniform {
    view_pos: vec2<f32>,
    half_size: vec2<f32>,
    clear_color: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> cam: CameraUniform;
