use phi_core::{Vec2, Vec3};
use phi_render::generate_primitive;
use phi_scene::MeshShape3D;

/// glTF puts the UV origin at the top left and green up, so the bitangent `w * cross(N, T)`
/// points to smaller v. A Blender glTF export with tangents has this sign on each triangle.
#[test]
fn built_in_shapes_have_gltf_tangent_frames() {
    for shape in [
        MeshShape3D::Cube,
        MeshShape3D::Sphere,
        MeshShape3D::Plane,
        MeshShape3D::Cylinder,
        MeshShape3D::Pyramid,
    ] {
        let mesh = generate_primitive(shape);
        for triangle in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|corner| &mesh.vertices[usize::from(triangle[corner])]);
            let edges = [b, c].map(|vertex| {
                (
                    Vec3::from_array(vertex.position) - Vec3::from_array(a.position),
                    Vec2::from_array(vertex.uv0) - Vec2::from_array(a.uv0),
                )
            });
            let [(e1, d1), (e2, d2)] = edges;
            let det = d1.x * d2.y - d2.x * d1.y;
            if det.abs() < 1e-6 {
                continue;
            }
            let along_u = (d2.y * e1 - d1.y * e2) / det;
            let along_v = (d1.x * e2 - d2.x * e1) / det;
            // A triangle at a sphere pole has no length along u.
            for vertex in [a, b, c] {
                let tangent = Vec3::from_slice(&vertex.tangent[..3]);
                let bitangent = vertex.tangent[3] * Vec3::from_array(vertex.normal).cross(tangent);
                assert!(
                    tangent.dot(along_u) >= 0.0 && bitangent.dot(along_v) < 0.0,
                    "{shape:?} triangle {triangle:?}: tangent {:?} does not follow u, or its \
                     bitangent {bitangent} does not point to smaller v",
                    vertex.tangent
                );
            }
        }
    }
}
