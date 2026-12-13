use super::*;

// Reuse the strip skeleton. Its tip joint turns a closed octahedron about (0, 1, 0).
fn octahedron(posed: bool) -> FrameDesc {
    let (mut root, mut bin) = posed_strip::mesh::skinned_mesh();
    let points = [
        [0.45_f32, 0., 0.],
        [0., 0.85, 0.],
        [-0.45, 0., 0.],
        [0., -0.85, 0.],
        [0., 0., 0.45],
        [0., 0., -0.45],
    ];
    let indices = [
        0_u16, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4, 1, 0, 5, 2, 1, 5, 3, 2, 5, 0, 3, 5,
    ];
    let mut write = |index: usize, data: Vec<u8>, count: usize| {
        let offset = root["bufferViews"][index]["byteOffset"].as_u64().unwrap() as usize;
        bin[offset..offset + data.len()].copy_from_slice(&data);
        root["accessors"][index]["count"] = json!(count);
    };
    let rotated = points.map(|[x, y, z]| if posed { [x, y, z] } else { [-y, x, z] });
    let positions = rotated.map(|[x, y, z]| [x, y + 1., z]);
    let normals = rotated.map(|v| Vec3::from_array(v).normalize().to_array());
    write(
        0,
        positions
            .into_iter()
            .flatten()
            .flat_map(f32::to_le_bytes)
            .collect(),
        6,
    );
    write(
        1,
        normals
            .into_iter()
            .flatten()
            .flat_map(f32::to_le_bytes)
            .collect(),
        6,
    );
    write(
        2,
        indices.into_iter().flat_map(u16::to_le_bytes).collect(),
        24,
    );
    write(
        3,
        [1_u16, 0, 0, 0]
            .repeat(6)
            .into_iter()
            .flat_map(u16::to_le_bytes)
            .collect(),
        6,
    );
    write(
        4,
        [1_f32, 0., 0., 0.]
            .repeat(6)
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect(),
        6,
    );
    root["accessors"][0]["min"] = json!([-0.85, 0.15, -0.45]);
    root["accessors"][0]["max"] = json!([0.85, 1.85, 0.45]);
    if posed {
        root["nodes"][1]["rotation"] =
            json!(phi_core::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2).to_array());
    }
    let reader = MemoryReader::default();
    reader
        .insert(posed_strip::STRIP_PATH, posed_strip::glb::glb(root, bin))
        .unwrap();
    reader.insert("assets/base.wesl", Vec::new()).unwrap();
    reader
        .insert(
            "assets/hull.wesl",
            include_bytes!("../game_material_draw/hull.wesl").to_vec(),
        )
        .unwrap();
    let material = json!({"kind":"mesh","shader":"assets/base.wesl",
        "passes":[{"shader":"assets/hull.wesl","cull":"front","params":{"width":7,"tint":[0,0,2,1]}}]});
    reader
        .insert(MATERIAL, material.to_string().into_bytes())
        .unwrap();
    let mut world = posed_strip::strip_world_from_reader(reader);
    let server = world.get_resource_mut::<AssetServer>().unwrap();
    server.add_loader(GameMaterialLoader);
    let file = server.load::<GameMaterial>(MATERIAL).unwrap();
    server
        .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
        .unwrap();
    let mut frame = FrameDesc::extract(&world);
    frame.meshes[0].material.file = Some(file);
    frame.graphics.msaa = phi_render::Msaa::Off;
    frame
}

#[test]
fn a_front_culled_hull_follows_the_skinned_smooth_normals() {
    let reference = octahedron(false);
    let posed = octahedron(true);
    assert!(posed.meshes[0].skin.is_some());
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let expected = renderer.render_to_rgba8(&reference, None).unwrap();
        let actual = renderer.render_to_rgba8(&posed, None).unwrap();
        let outline = actual
            .chunks_exact(4)
            .filter(|p| p[2] > p[1].saturating_add(80))
            .count();
        assert!(outline > 250, "{level:?} outline covers {outline} pixels");
        let difference = different_pixels(&expected, &actual, 6);
        assert!(difference <= 32, "{level:?} differs at {difference} pixels");
    }
}
