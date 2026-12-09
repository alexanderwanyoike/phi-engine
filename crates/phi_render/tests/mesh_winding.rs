use phi_core::Vec3;
use phi_render::generate_primitive;
use phi_scene::MeshShape3D;

#[test]
fn each_non_degenerate_triangle_of_a_builtin_mesh_faces_its_normals() {
    for shape in [
        MeshShape3D::Cube,
        MeshShape3D::Sphere,
        MeshShape3D::Plane,
        MeshShape3D::Cylinder,
        MeshShape3D::Pyramid,
    ] {
        let mesh = generate_primitive(shape);
        for &triangle in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|index| mesh.vertices[usize::from(index)]);
            let [a_pos, b_pos, c_pos] = [a, b, c].map(|vertex| Vec3::from_array(vertex.position));
            let face = (b_pos - a_pos).cross(c_pos - a_pos);
            if face.length_squared() < 1.0e-12 {
                continue;
            }
            let normal = Vec3::from_array(a.normal)
                + Vec3::from_array(b.normal)
                + Vec3::from_array(c.normal);
            assert!(face.dot(normal) > 0.0, "{shape:?} {triangle:?}");
        }
    }
}
