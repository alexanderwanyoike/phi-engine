// Hook types and defaults follow the spatial shader model of Godot 4.4 (MIT).
// See THIRD_PARTY.md.
struct Vertex {
    position: vec3<f32>,
    normal: vec3<f32>,
    smooth_normal: vec3<f32>,
    uv: vec2<f32>,
    color: vec4<f32>,
    clip: vec4<f32>,
};

struct Surface {
    albedo: vec4<f32>,
    emissive: vec3<f32>,
    normal: vec3<f32>,
    metallic: f32,
    roughness: f32,
};

struct SurfaceInput {
    world_position: vec3<f32>,
    normal: vec3<f32>,
    view: vec3<f32>,
    uv: vec2<f32>,
    color: vec4<f32>,
    screen: vec2<f32>,
    time: f32,
    surface: Surface,
};

fn default_vertex(v: Vertex) -> Vertex {
    return v;
}

fn default_surface(s: SurfaceInput) -> Surface {
    return s.surface;
}
