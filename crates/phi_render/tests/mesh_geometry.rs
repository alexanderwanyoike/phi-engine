use phi_core::Vec3;
use phi_render::generate_primitive;
use phi_scene::MeshShape3D;

#[test]
fn built_in_vertices_have_texture_coordinates_and_an_orthonormal_tangent() {
    for shape in [
        MeshShape3D::Cube,
        MeshShape3D::Plane,
        MeshShape3D::Sphere,
        MeshShape3D::Cylinder,
        MeshShape3D::Pyramid,
    ] {
        for vertex in generate_primitive(shape).vertices {
            assert!(
                vertex.uv0.iter().all(|uv| (0.0..=1.0).contains(uv)),
                "{shape:?}"
            );
            let normal = Vec3::from_array(vertex.normal);
            let [x, y, z, handedness] = vertex.tangent;
            let tangent = Vec3::new(x, y, z);
            assert!((tangent.length_squared() - 1.0).abs() < 1e-5, "{shape:?}");
            assert!(normal.dot(tangent).abs() < 1e-5, "{shape:?}");
            assert_eq!(handedness.abs(), 1.0, "{shape:?}");
        }
    }
}
