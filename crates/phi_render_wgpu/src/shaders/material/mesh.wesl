import super::super::mesh_vertex::MeshVertexIn;
import super::vertex::material_vertex;

struct Scene3DUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_dir_intensity: vec4<f32>, // xyz direction (pointing toward scene), w intensity
    sun_color: vec4<f32>,
    sky_ambient: vec4<f32>,
    ground_ambient: vec4<f32>,
    fog_color: vec4<f32>,
    fog_params: vec4<f32>, // x: density
    sky_light: vec4<f32>, // intensity, sin, cos, last mip
    view_size_time: vec4<f32>, // xy: view width and height, z: game time in seconds
};

@group(0) @binding(0)
var<uniform> scene: Scene3DUniform;

struct InstanceIn {
    @location(2) model_0: vec4<f32>,
    @location(3) model_1: vec4<f32>,
    @location(4) model_2: vec4<f32>,
    @location(5) model_3: vec4<f32>,
    @location(6) albedo: vec4<f32>,
    @location(7) emissive_str: vec4<f32>,  // rgb, emissive_strength
    @location(8) pbr_params: vec4<f32>,    // metallic, roughness, skip shadows, alpha cutoff
    @location(9) light_indices: vec4<u32>, // four 8-bit point light indices in each word
    @location(10) light_count: u32,
    @location(13) material_flags: vec3<u32>, // alpha mode, mirrored transform, screen mapping
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) albedo: vec4<f32>,
    @location(3) emissive: vec3<f32>,
    @location(4) pbr: vec4<f32>, // metallic, roughness, skip shadows, alpha cutoff
    // The GLSL back end of naga cannot use the first vertex, and all vertices of an instance
    // have the same light list, so any vertex is correct.
    @location(5) @interpolate(flat, either) light_indices: vec4<u32>,
    @location(6) @interpolate(flat, either) light_count: u32,
    @location(7) @interpolate(flat, either) material_flags: vec3<u32>,
    @location(8) uv: vec2<f32>,
    @location(9) color: vec4<f32>,
};


fn mesh_vertex(v: MeshVertexIn, inst: InstanceIn) -> VertexOut {
    let model = mat4x4<f32>(inst.model_0, inst.model_1, inst.model_2, inst.model_3);
    let vertex = material_vertex(v, model, scene.view_proj);

    var out: VertexOut;
    out.clip_pos = vertex.clip;
    out.world_pos = vertex.position;
    out.world_normal = vertex.normal;
    out.albedo = inst.albedo;
    out.emissive = inst.emissive_str.rgb * inst.emissive_str.w;
    out.pbr = inst.pbr_params;
    out.material_flags = inst.material_flags;
    out.light_indices = inst.light_indices;
    out.light_count = inst.light_count;
    out.uv = vertex.uv;
    out.color = vertex.color;
    return out;
}
