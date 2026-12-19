import super::mesh_vertex::MeshVertexIn;
import super::material::vertex::material_vertex;

@group(0) @binding(0) var<storage, read_write> probe: array<vec4<f32>>;

@compute @workgroup_size(1)
fn test_material_vertex() {
    let position = vec3<f32>(1.0, 2.0, 3.0);
    let normal = vec3<f32>(0.0, 1.0, 0.0);
    let color = vec4<f32>(0.25, 0.5, 0.75, 0.5);
    let uv_smooth = vec4<f32>(0.25, 0.75, 2.0 / 3.0, 2.0 / 3.0);
    let tangent = vec4<f32>(1.0, 0.0, 0.0, -1.0);
    @if(skinned)
    let input = MeshVertexIn(position, normal, color, uv_smooth, tangent, vec4<u32>(0u), vec4<f32>(1.0, 0.0, 0.0, 0.0));
    @if(!skinned)
    let input = MeshVertexIn(position, normal, color, uv_smooth, tangent);
    let model = mat4x4<f32>(
        vec4<f32>(2.0, 0.0, 0.0, 0.0),
        vec4<f32>(0.0, 3.0, 0.0, 0.0),
        vec4<f32>(0.0, 0.0, 4.0, 0.0),
        vec4<f32>(5.0, 6.0, 7.0, 1.0),
    );
    let clip_from_world = mat4x4<f32>(
        vec4<f32>(1.0, 0.0, 0.0, 0.0),
        vec4<f32>(0.0, 1.0, 0.0, 0.0),
        vec4<f32>(0.0, 0.0, 1.0, 0.0),
        vec4<f32>(0.0, 0.0, 0.0, 1.0),
    );
    let vertex = material_vertex(input, model, clip_from_world).vertex;
    probe[0] = vec4<f32>(vertex.position, 1.0);
    probe[1] = vec4<f32>(vertex.normal, 1.0);
    probe[2] = vec4<f32>(vertex.smooth_normal, 1.0);
    probe[3] = vertex.color;
    probe[4] = vec4<f32>(vertex.uv, 0.0, 1.0);
    probe[5] = material_vertex(input, model, clip_from_world).tangent;
    let mirrored = mat4x4<f32>(-model[0], model[1], model[2], model[3]);
    probe[6] = material_vertex(input, mirrored, clip_from_world).tangent;
}
