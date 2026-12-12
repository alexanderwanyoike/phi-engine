use phi_core::Vec3;
use phi_render::Vertex3D;
use phi_scene::Mesh;

fn mesh(positions: Vec<[f32; 3]>, normals: Vec<[f32; 3]>, indices: Vec<u32>) -> Mesh {
    Mesh {
        positions,
        normals,
        uv0: None,
        uv1: None,
        tangents: None,
        colors: None,
        indices,
        joints: None,
        weights: None,
        joint_boxes: Vec::new(),
        bounds: (Vec3::ZERO, Vec3::ZERO),
    }
}

#[test]
fn duplicate_positions_use_corner_angles_but_keep_their_own_normals_and_colors() {
    let mut mesh = mesh(
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [-0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            [0.0, 3.0, 3.0],
        ],
        [[0.0, 0.0, 1.0]; 3]
            .into_iter()
            .chain([[1.0, 0.0, 0.0]; 3])
            .collect(),
        vec![0, 1, 2, 3, 4, 5],
    );
    let colors = vec![
        [0.25, 0.5, 0.75, 1.0],
        [1.0; 4],
        [1.0; 4],
        [0.5, 0.25, 0.0, 0.5],
        [1.0; 4],
        [1.0; 4],
    ];
    mesh.colors = Some(colors.clone());
    let vertices = Vertex3D::from_mesh(&mesh);
    // The shared origin has a 90 degree +Z face and a 45 degree +X face.
    // Their different areas must not change the 2:1 ratio.
    let expected = [1.0 / 3.0, 0.0];
    assert_eq!(vertices[0].smooth_normal_oct, expected);
    assert_eq!(vertices[3].smooth_normal_oct, expected);
    for (index, vertex) in vertices.iter().enumerate() {
        assert_eq!(vertex.normal, mesh.normals[index]);
        assert_eq!(vertex.color, colors[index]);
    }
}

#[test]
fn isolated_and_degenerate_groups_have_one_finite_fallback_direction() {
    let mesh = mesh(
        vec![
            [0.0; 3],
            [-0.0, 0.0, 0.0],
            [f32::EPSILON, 0.0, 0.0],
            [2.0, 0.0, 0.0],
        ],
        vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0; 3]],
        vec![0, 1, 1],
    );
    let vertices = Vertex3D::from_mesh(&mesh);
    assert_eq!(vertices[0].smooth_normal_oct, [1.0, 0.0]);
    assert_eq!(vertices[1].smooth_normal_oct, vertices[0].smooth_normal_oct);
    assert_eq!(vertices[2].smooth_normal_oct, [0.0, -1.0]);
    assert_eq!(vertices[3].smooth_normal_oct, [0.0, 1.0]);
    assert!(vertices.iter().all(|vertex| vertex.color == [1.0; 4]));
}

#[test]
fn large_finite_positions_keep_a_unit_face_direction() {
    let mesh = mesh(
        vec![[0.0; 3], [f32::MAX, 0.0, 0.0], [0.0, f32::MAX, 0.0]],
        vec![[1.0, 0.0, 0.0]; 3],
        vec![0, 1, 2],
    );
    let vertices = Vertex3D::from_mesh(&mesh);
    assert!(vertices
        .iter()
        .all(|vertex| vertex.smooth_normal_oct == [0.0, 0.0]));
}
