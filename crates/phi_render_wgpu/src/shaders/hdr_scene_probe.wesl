import super::scene_color::scene_color;

@group(0) @binding(0) var<storage, read_write> probe: array<vec4<f32>>;

@compute @workgroup_size(1)
fn test_hdr_output() {
    probe[0] = scene_color(vec3<f32>(126800.0, 7.0, 0.0), 1.0, vec2<f32>(0.0));
}
