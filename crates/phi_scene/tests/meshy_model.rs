mod meshy_fixture;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::Vec3;
use phi_scene::{GltfLoader, Image, MaterialFile, Mesh, Model};

const FILE: &str = "assets/models/meshy.glb";

#[test]
fn the_meshy_fixture_loads_its_mesh_tangents_and_four_textures() {
    let source = meshy_fixture::glb(meshy_fixture::Cells::default());
    let parsed = gltf::Gltf::from_slice(&source).unwrap();
    let primitive = parsed.meshes().next().unwrap().primitives().next().unwrap();
    assert!(primitive.get(&gltf::Semantic::Tangents).is_none());
    assert_eq!(primitive.indices().unwrap().count(), 90_000);
    assert_eq!(
        primitive.indices().unwrap().data_type(),
        gltf::accessor::DataType::U32
    );
    assert_eq!(parsed.meshes().count(), 1);
    assert_eq!(parsed.textures().count(), 4);
    assert!(primitive.get(&gltf::Semantic::Positions).is_some());
    assert!(primitive.get(&gltf::Semantic::Normals).is_some());
    assert!(primitive.get(&gltf::Semantic::TexCoords(0)).is_some());
    let material = primitive.material();
    let pbr = material.pbr_metallic_roughness();
    assert_eq!(pbr.base_color_texture().unwrap().texture().index(), 0);
    assert_eq!(
        pbr.metallic_roughness_texture().unwrap().texture().index(),
        1
    );
    assert_eq!(material.normal_texture().unwrap().texture().index(), 2);
    assert_eq!(material.emissive_texture().unwrap().texture().index(), 3);
    for image in parsed.images() {
        assert!(matches!(
            image.source(),
            gltf::image::Source::View {
                mime_type: "image/jpeg",
                ..
            }
        ));
    }

    let reader = MemoryReader::default();
    reader.insert(FILE, source).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let model = server.load::<Model>(FILE).unwrap();
    server.poll();
    assert_eq!(server.handle_state(model), Some(LoadState::Ready));

    let mesh = server
        .load::<Mesh>(&format!("{FILE}#Mesh0/Primitive0"))
        .unwrap();
    let meshes = server.assets::<Mesh>();
    let mesh = meshes.get(mesh).unwrap();
    assert_eq!(mesh.indices.len(), 90_000);
    assert!(mesh
        .indices
        .iter()
        .any(|&index| index > u32::from(u16::MAX)));
    assert_eq!(mesh.positions.len(), 90_000);
    assert_eq!(mesh.uv0.as_ref().unwrap().len(), mesh.positions.len());
    let tangents = mesh
        .tangents
        .as_ref()
        .expect("normal mapping needs tangents");
    assert_eq!(tangents.len(), mesh.positions.len());
    for (&normal, tangent) in mesh.normals.iter().zip(tangents) {
        let tangent_xyz = Vec3::new(tangent[0], tangent[1], tangent[2]);
        assert!((tangent_xyz.length() - 1.0).abs() < 1e-4);
        assert!(Vec3::from_array(normal).dot(tangent_xyz).abs() < 1e-4);
        assert_eq!(tangent[3].abs(), 1.0);
    }

    for index in 0..4 {
        let handle = server
            .load::<Image>(&format!("{FILE}#Texture{index}"))
            .unwrap();
        let images = server.assets::<Image>();
        let image = images.get(handle).expect("four ready embedded textures");
        assert_eq!((image.width(), image.height()), (256, 256));
        let mips = image.mips().unwrap();
        assert_eq!(mips.len(), 9);
        assert_eq!(mips[0].len(), 256 * 256 * 4);
    }
    let material = server
        .load::<MaterialFile>(&format!("{FILE}#Material0"))
        .unwrap();
    let materials = server.assets::<MaterialFile>();
    let material = materials.get(material).unwrap();
    assert!(material.emissive.to_array()[0] > 0.0);
    assert_eq!(
        material
            .base_color_texture
            .as_ref()
            .unwrap()
            .image_path()
            .unwrap()
            .to_string(),
        format!("{FILE}#Texture0")
    );
    assert_eq!(
        material
            .emissive_texture
            .as_ref()
            .unwrap()
            .image_path()
            .unwrap()
            .to_string(),
        format!("{FILE}#Texture3")
    );
    assert_eq!(
        material
            .metallic_roughness_texture
            .as_ref()
            .unwrap()
            .image_path()
            .unwrap()
            .to_string(),
        format!("{FILE}#Texture1")
    );
    assert_eq!(material.occlusion_texture, None);
    let models = server.assets::<Model>();
    assert_eq!(models.get(model).unwrap().nodes().len(), 1);
}

#[test]
fn a_meshy_fixture_with_fewer_cells_keeps_the_four_maps_in_under_500_kb() {
    let source = meshy_fixture::glb(meshy_fixture::Cells { ring: 48, tube: 24 });
    assert!(source.len() < 500 * 1024, "{} bytes", source.len());
    let parsed = gltf::Gltf::from_slice(&source).unwrap();
    assert_eq!(parsed.textures().count(), 4);
}
