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
            assert_eq!(vertex.color, [1.0; 4], "{shape:?}");
            assert!(
                vertex
                    .smooth_normal_oct
                    .iter()
                    .all(|value| (-1.0..=1.0).contains(value)),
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

#[test]
fn cube_vertices_pack_angle_weighted_smooth_normals_and_white_colors() {
    let mesh = generate_primitive(MeshShape3D::Cube);
    for (position, expected_oct) in [
        ([0.5, 0.5, 0.5], [1.0 / 3.0, 1.0 / 3.0]),
        ([0.5, 0.5, -0.5], [2.0 / 3.0, 2.0 / 3.0]),
    ] {
        let corners: Vec<_> = mesh
            .vertices
            .iter()
            .filter(|v| v.position == position)
            .collect();
        assert_eq!(corners.len(), 3);
        for vertex in corners {
            let words: &[f32] = bytemuck::cast_slice(std::slice::from_ref(vertex));
            assert_eq!(words.len(), 18);
            assert_eq!(&words[3..6], &vertex.normal);
            assert_eq!(&words[6..8], &vertex.uv0);
            for (actual, expected) in words[8..10].iter().zip(expected_oct) {
                assert!((actual - expected).abs() < 1e-6);
            }
            assert_eq!(&words[10..14], &vertex.tangent);
            assert_eq!(&words[14..18], &[1.0; 4]);
        }
    }
}

#[test]
fn sphere_smooth_normals_join_the_uv_seam() {
    let sphere = generate_primitive(MeshShape3D::Sphere);
    let width = sphere
        .vertices
        .iter()
        .position(|v| v.uv0[0] == 1.0)
        .unwrap()
        + 1;
    for ring in sphere.vertices.chunks_exact(width) {
        assert_eq!(
            ring[0].smooth_normal_oct,
            ring[width - 1].smooth_normal_oct,
            "ring at v={}",
            ring[0].uv0[1]
        );
    }
}

#[test]
fn sphere_smooth_normals_point_outward_at_both_poles() {
    let sphere = generate_primitive(MeshShape3D::Sphere);
    for y in [-0.5, 0.5] {
        let pole: Vec<_> = sphere
            .vertices
            .iter()
            .filter(|vertex| vertex.position[1] == y)
            .collect();
        assert!(pole.len() > 1);
        for vertex in &pole {
            assert!(
                vertex.smooth_normal_oct[0].abs() < 1e-6,
                "{y}: {:?}",
                vertex.smooth_normal_oct
            );
            assert!(
                (vertex.smooth_normal_oct[1] - 2.0 * y).abs() < 1e-6,
                "{y}: {:?}",
                vertex.smooth_normal_oct
            );
            assert_eq!(vertex.smooth_normal_oct, pole[0].smooth_normal_oct);
        }
    }
}

#[test]
fn cylinder_smooth_normals_join_the_side_and_cap_uv_seams() {
    let cylinder = generate_primitive(MeshShape3D::Cylinder);
    for y in [-0.5, 0.5] {
        let seam: Vec<_> = cylinder
            .vertices
            .iter()
            .filter(|v| {
                v.position[1] == y
                    && (v.position[0] - 0.5).abs() < 1e-6
                    && v.position[2].abs() < 1e-6
            })
            .collect();
        assert_eq!(seam.len(), 4);
        for vertex in &seam[1..] {
            assert_eq!(vertex.smooth_normal_oct, seam[0].smooth_normal_oct);
        }
    }
}
