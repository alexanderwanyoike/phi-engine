import super::super::mesh_vertex::MeshVertexIn;
import super::super::view::clip_from_world;
import super::vertex::material_vertex;

struct InstanceIn {
    @location(2) model_0: vec4<f32>,
    @location(3) model_1: vec4<f32>,
    @location(4) model_2: vec4<f32>,
    @location(5) model_3: vec4<f32>,
    @location(6) albedo: vec4<f32>,
    @location(7) emissive_str: vec4<f32>,  // rgb, emissive_strength
    @location(8) pbr_params: vec4<f32>,    // metallic, roughness, skip shadows, alpha cutoff
    @location(9) light_indices: vec4<u32>, // four 8-bit point light indices in each word
    @location(13) material_flags: vec4<u32>, // flag bits (see surface.wesl), normal scale, occlusion strength, light count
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
    @location(6) world_tangent: vec4<f32>,
    @location(7) @interpolate(flat, either) material_flags: vec4<u32>,
    @location(8) uv: vec2<f32>,
    @location(9) color: vec4<f32>,
};


fn mesh_vertex(v: MeshVertexIn, inst: InstanceIn) -> VertexOut {
    let model = mat4x4<f32>(inst.model_0, inst.model_1, inst.model_2, inst.model_3);
    let material = material_vertex(v, model, clip_from_world());
    let vertex = material.vertex;

    var out: VertexOut;
    out.clip_pos = vertex.clip;
    out.world_pos = vertex.position;
    out.world_normal = vertex.normal;
    out.world_tangent = material.tangent;
    out.albedo = inst.albedo;
    out.emissive = inst.emissive_str.rgb * inst.emissive_str.w;
    out.pbr = inst.pbr_params;
    out.material_flags = inst.material_flags;
    out.light_indices = inst.light_indices;
    out.uv = vertex.uv;
    out.color = vertex.color;
    return out;
}
