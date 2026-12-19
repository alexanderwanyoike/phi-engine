mod gltf_fixture;
#[path = "gltf_fixture/vertex_colors.rs"]
mod vertex_colors;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_scene::{inspect_gltf, AlphaMode, GltfLoader, MaterialFile};
use serde_json::json;

const FILE: &str = "assets/models/material.glb";

#[test]
fn a_mask_material_preserves_its_cutoff() {
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["materials"] = json!([{"alphaMode": "MASK", "alphaCutoff": 0.25}]);
    root["meshes"][0]["primitives"][0]["material"] = json!(0);
    let reader = MemoryReader::default();
    reader.insert(FILE, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server
        .load::<MaterialFile>(&format!("{FILE}#Material0"))
        .unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let materials = server.assets::<MaterialFile>();
    let material = materials.get(handle).unwrap();
    assert_eq!(material.alpha_mode, AlphaMode::Mask);
    assert_eq!(material.alpha_cutoff, 0.25);
    assert!(!material.double_sided);
}

#[test]
fn all_material_values_and_default_emissive_strength_load() {
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["extensionsUsed"] = json!(["KHR_materials_emissive_strength"]);
    root["materials"] = json!([
        {
            "pbrMetallicRoughness": {
                "baseColorFactor": [0.2, 0.4, 0.6, 0.8],
                "metallicFactor": 0.3,
                "roughnessFactor": 0.7
            },
            "emissiveFactor": [0.1, 0.2, 0.3],
            "extensions": {"KHR_materials_emissive_strength": {"emissiveStrength": 3.0}},
            "doubleSided": true,
            "alphaMode": "BLEND"
        },
        {"emissiveFactor": [0.2, 0.4, 0.5]}
    ]);
    root["meshes"][0]["primitives"][0]["material"] = json!(0);
    let reader = MemoryReader::default();
    reader.insert(FILE, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let explicit = server
        .load::<MaterialFile>(&format!("{FILE}#Material0"))
        .unwrap();
    let implicit = server
        .load::<MaterialFile>(&format!("{FILE}#Material1"))
        .unwrap();
    server.poll();
    let materials = server.assets::<MaterialFile>();
    let material = materials.get(explicit).unwrap();
    assert_eq!(material.albedo.to_array(), [0.2, 0.4, 0.6, 0.8]);
    assert_eq!(material.metallic, 0.3);
    assert_eq!(material.roughness, 0.7);
    assert_eq!(material.emissive.to_array(), [0.1, 0.2, 0.3, 1.0]);
    assert_eq!(material.emissive_strength, 3.0);
    assert_eq!(material.alpha_mode, AlphaMode::Blend);
    assert_eq!(material.alpha_cutoff, 0.5);
    assert!(material.double_sided);

    let default = materials.get(implicit).unwrap();
    assert_eq!(default.albedo.to_array(), [1.0; 4]);
    assert_eq!(default.metallic, 1.0);
    assert_eq!(default.roughness, 1.0);
    assert_eq!(default.emissive_strength, 1.0);
    assert_eq!(default.alpha_mode, AlphaMode::Opaque);
    assert_eq!(default.alpha_cutoff, 0.5);
    assert!(!default.double_sided);
}

fn normal_map_quad() -> (serde_json::Value, Vec<u8>) {
    use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
    let (mut root, mut bin) = gltf_fixture::indexed_mesh(4, &[0, 1, 2, 2, 1, 3]);
    bin[36..48].copy_from_slice(
        &[1.0_f32, 1.0, 0.0]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    let uv_offset = bin.len();
    bin.extend(
        [0.0_f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0]
            .into_iter()
            .flat_map(f32::to_le_bytes),
    );
    let image_offset = bin.len();
    let mut pixels = Vec::new();
    PngEncoder::new(&mut pixels)
        .write_image(&[128, 128, 255, 255], 1, 1, ExtendedColorType::Rgba8)
        .unwrap();
    bin.extend(&pixels);
    root["bufferViews"].as_array_mut().unwrap().extend([
        json!({"buffer": 0, "byteOffset": uv_offset, "byteLength": 32}),
        json!({"buffer": 0, "byteOffset": image_offset, "byteLength": pixels.len()}),
    ]);
    root["accessors"]
        .as_array_mut()
        .unwrap()
        .push(json!({"bufferView": 3, "componentType": 5126, "count": 4, "type": "VEC2"}));
    root["buffers"][0]["byteLength"] = json!(bin.len());
    root["images"] = json!([{"bufferView": 4, "mimeType": "image/png"}]);
    root["samplers"] =
        json!([{"wrapS": 33071, "wrapT": 33648, "magFilter": 9728, "minFilter": 9986}]);
    root["textures"] = json!([{"source": 0, "sampler": 0}, {"source": 0}]);
    root["materials"] = json!([{"normalTexture": {"index": 0}}]);
    root["meshes"][0]["primitives"][0]["attributes"]["TEXCOORD_0"] = json!(3);
    root["meshes"][0]["primitives"][0]["material"] = json!(0);
    (root, bin)
}

#[test]
fn a_normal_map_quad_gets_tangents_and_texture_samplers() {
    use phi_scene::{Image, ImageSampling, ImageWrap, Mesh};
    let (root, bin) = normal_map_quad();
    let reader = MemoryReader::default();
    reader.insert(FILE, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let mesh = server
        .load::<Mesh>(&format!("{FILE}#Mesh0/Primitive0"))
        .unwrap();
    let texture = server.load::<Image>(&format!("{FILE}#Texture0")).unwrap();
    let default = server.load::<Image>(&format!("{FILE}#Texture1")).unwrap();
    server.poll();
    let meshes = server.assets::<Mesh>();
    let mesh = meshes.get(mesh).unwrap();
    let tangents = mesh.tangents.as_ref().unwrap();
    assert_eq!(tangents.len(), mesh.positions.len());
    // v grows with y on this quad, so the bitangent points to -y, the top of the image. A
    // Blender glTF export with tangents has this sign.
    for tangent in tangents {
        assert_eq!(*tangent, [1.0, 0.0, 0.0, -1.0]);
    }

    let images = server.assets::<Image>();
    let image = images.get(texture).unwrap();
    assert_eq!(image.mips().unwrap()[0], [128, 128, 255, 255]);
    assert_eq!(image.sampler.wrap_u, ImageWrap::Clamp);
    assert_eq!(image.sampler.wrap_v, ImageWrap::Mirror);
    assert_eq!(image.sampler.mag_filter, ImageSampling::Nearest);
    assert_eq!(image.sampler.min_filter, ImageSampling::Nearest);
    assert_eq!(image.sampler.mip_filter, ImageSampling::Linear);
    let image = images.get(default).unwrap();
    assert_eq!(image.sampler.wrap_u, ImageWrap::Repeat);
    assert_eq!(image.sampler.wrap_v, ImageWrap::Repeat);
}

#[test]
fn tangent_frame_splits_keep_the_color_of_each_vertex() {
    use phi_scene::Mesh;
    let (mut root, mut bin) = normal_map_quad();
    let uv_offset = root["bufferViews"][3]["byteOffset"].as_u64().unwrap() as usize;
    bin[uv_offset + 24..uv_offset + 32].fill(0);
    let colors = [
        [255, 0, 0, 255],
        [0, 255, 0, 255],
        [0, 0, 255, 255],
        [255, 255, 0, 0],
    ];
    vertex_colors::add_colors(
        &mut root,
        &mut bin,
        &colors.into_iter().flatten().collect::<Vec<_>>(),
        json!({"componentType": 5121, "count": 4, "type": "VEC4", "normalized": true}),
    );
    let reader = MemoryReader::default();
    reader.insert(FILE, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server
        .load::<Mesh>(&format!("{FILE}#Mesh0/Primitive0"))
        .unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let meshes = server.assets::<Mesh>();
    let mesh = meshes.get(handle).unwrap();
    let actual = mesh.colors.as_ref().unwrap();
    assert!(
        mesh.positions.len() > 4,
        "The mirrored UV seam must split vertices"
    );
    assert_eq!(actual.len(), mesh.positions.len());
    let source_positions = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
    ];
    for (position, color) in mesh.positions.iter().zip(actual) {
        let index = source_positions.iter().position(|p| p == position).unwrap();
        assert_eq!(
            *color,
            colors[index].map(|component| component as f32 / 255.0)
        );
    }
}

#[test]
fn version_fourteen_materials_get_opaque_defaults() {
    let mut value = serde_json::to_value(MaterialFile::default()).unwrap();
    let fields = value.as_object_mut().unwrap();
    for key in ["alpha_mode", "alpha_cutoff", "double_sided"] {
        fields.remove(key);
    }
    let scene: phi_scene::SceneDocument = serde_json::from_value(json!({
        "version": 14,
        "entities": [{"mesh3d": {"shape": "cube", "material": value, "visible": true}}]
    }))
    .unwrap();
    assert_eq!(scene.version, 22);
    let material = &scene.entities[0]
        .as_entity()
        .unwrap()
        .mesh3d
        .as_ref()
        .unwrap()
        .material;
    assert_eq!(material.alpha_mode, AlphaMode::Opaque);
    assert_eq!(material.alpha_cutoff, 0.5);
    assert!(!material.double_sided);
}

#[test]
fn a_negative_gltf_alpha_cutoff_reports_the_material_path() {
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["materials"] = json!([{"alphaMode": "MASK", "alphaCutoff": -0.2}]);
    root["meshes"][0]["primitives"][0]["material"] = json!(0);
    let reader = MemoryReader::default();
    reader.insert(FILE, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let path = format!("{FILE}#Material0");
    let handle = server.load::<MaterialFile>(&path).unwrap();
    server.poll();
    assert!(matches!(
        server.handle_state(handle),
        Some(LoadState::Failed(phi_asset::AssetError::Parse { path: failed, cause, .. }))
            if failed == path && cause.contains("cutoff")
    ));
}

#[test]
fn scene_and_wire_materials_refuse_negative_cutoffs_but_accept_values_above_one() {
    let mut scene_value = serde_json::to_value(MaterialFile::default()).unwrap();
    let mut wire_value = serde_json::to_value(
        MaterialFile::default()
            .without_textures::<()>()
            .map_color(phi_core::Color::to_array),
    )
    .unwrap();
    scene_value["alpha_cutoff"] = json!(-0.25);
    wire_value["alpha_cutoff"] = json!(-0.25);
    assert!(serde_json::from_value::<MaterialFile>(scene_value.clone()).is_err());
    assert!(
        serde_json::from_value::<phi_scene::Material<[f32; 4], ()>>(wire_value.clone()).is_err()
    );
    scene_value["alpha_cutoff"] = json!(2.0);
    wire_value["alpha_cutoff"] = json!(2.0);
    assert_eq!(
        serde_json::from_value::<MaterialFile>(scene_value)
            .unwrap()
            .alpha_cutoff,
        2.0
    );
    assert_eq!(
        serde_json::from_value::<phi_scene::Material<[f32; 4], ()>>(wire_value)
            .unwrap()
            .alpha_cutoff,
        2.0
    );
}

#[test]
fn a_khr_materials_unlit_material_loads_as_unlit_with_no_warning() {
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["extensionsUsed"] = json!(["KHR_materials_unlit"]);
    root["materials"] = json!([
        {"extensions": {"KHR_materials_unlit": {}}},
        {}
    ]);
    root["meshes"][0]["primitives"][0]["material"] = json!(0);
    let bytes = gltf_fixture::glb(root, bin);
    let report = inspect_gltf(&bytes, FILE).unwrap();
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let reader = MemoryReader::default();
    reader.insert(FILE, bytes).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let unlit = server
        .load::<MaterialFile>(&format!("{FILE}#Material0"))
        .unwrap();
    let lit = server
        .load::<MaterialFile>(&format!("{FILE}#Material1"))
        .unwrap();
    server.poll();
    let materials = server.assets::<MaterialFile>();
    assert!(materials.get(unlit).unwrap().unlit);
    assert!(!materials.get(lit).unwrap().unlit);
}

#[test]
fn metal_rough_and_occlusion_maps_load_from_uv_set_0_with_the_strength() {
    let (mut root, bin) = normal_map_quad();
    root["materials"] = json!([
        {
            "pbrMetallicRoughness": {"metallicRoughnessTexture": {"index": 0}},
            "occlusionTexture": {"index": 1, "strength": 0.4}
        },
        {
            "pbrMetallicRoughness": {"metallicRoughnessTexture": {"index": 0, "texCoord": 1}},
            "occlusionTexture": {"index": 1, "texCoord": 1}
        }
    ]);
    let bytes = gltf_fixture::glb(root, bin);
    let report = inspect_gltf(&bytes, FILE).unwrap();
    assert_eq!(
        report.warnings,
        [
            "Material1 metallic and roughness texture uses texture coordinates 1; only set 0 is supported.",
            "Material1 occlusion texture uses texture coordinates 1; only set 0 is supported.",
        ]
    );
    let reader = MemoryReader::default();
    reader.insert(FILE, bytes).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let mapped = server
        .load::<MaterialFile>(&format!("{FILE}#Material0"))
        .unwrap();
    let skipped = server
        .load::<MaterialFile>(&format!("{FILE}#Material1"))
        .unwrap();
    server.poll();
    let materials = server.assets::<MaterialFile>();
    let path = |link: Option<&phi_scene::TextureFileLink>| {
        link.and_then(phi_scene::TextureFileLink::image_path)
            .map(ToString::to_string)
    };
    let mapped = materials.get(mapped).unwrap();
    assert_eq!(
        path(mapped.metallic_roughness_texture.as_ref()),
        Some(format!("{FILE}#Texture0"))
    );
    assert_eq!(
        path(mapped.occlusion_texture.as_ref()),
        Some(format!("{FILE}#Texture1"))
    );
    assert_eq!(mapped.occlusion_strength, 0.4);
    let skipped = materials.get(skipped).unwrap();
    assert_eq!(skipped.metallic_roughness_texture, None);
    assert_eq!(skipped.occlusion_texture, None);
    assert_eq!(skipped.occlusion_strength, 1.0);
}

#[test]
fn a_gltf_occlusion_strength_above_1_reports_the_material_path() {
    let (mut root, bin) = normal_map_quad();
    root["materials"] = json!([{"occlusionTexture": {"index": 1, "strength": 1.5}}]);
    let reader = MemoryReader::default();
    reader.insert(FILE, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let path = format!("{FILE}#Material0");
    let handle = server.load::<MaterialFile>(&path).unwrap();
    server.poll();
    let state = server.handle_state(handle);
    assert!(
        matches!(
            &state,
            Some(LoadState::Failed(phi_asset::AssetError::Parse { path: failed, cause, .. }))
                if *failed == path && cause.contains(
                    "occlusionTexture.strength: needs a number from 0 to 1, such as 1. It is 1.5"
                )
        ),
        "{state:?}"
    );
}

fn load_primitive(root: serde_json::Value, bin: Vec<u8>) -> phi_scene::Mesh {
    use phi_scene::Mesh;
    let reader = MemoryReader::default();
    reader.insert(FILE, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server
        .load::<Mesh>(&format!("{FILE}#Mesh0/Primitive0"))
        .unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    Mesh::clone(&server.assets::<Mesh>().get(handle).unwrap())
}

#[test]
fn a_primitive_with_uv0_and_no_normal_map_gets_tangents_at_load() {
    let (mut root, bin) = normal_map_quad();
    root["materials"] = json!([{}]);
    let mesh = load_primitive(root, bin);
    assert_eq!(
        mesh.tangents,
        Some(vec![[1.0, 0.0, 0.0, -1.0]; mesh.positions.len()])
    );
}

#[test]
fn a_normal_map_on_a_primitive_with_no_uv0_loads_with_no_tangents() {
    let (mut root, bin) = normal_map_quad();
    root["meshes"][0]["primitives"][0]["attributes"]
        .as_object_mut()
        .unwrap()
        .remove("TEXCOORD_0");
    let mesh = load_primitive(root, bin);
    assert_eq!(mesh.uv0, None);
    assert_eq!(mesh.tangents, None);
}

#[test]
fn a_normal_map_loads_from_uv_set_0_with_its_scale() {
    let (mut root, bin) = normal_map_quad();
    root["materials"] = json!([
        {"normalTexture": {"index": 0, "scale": -0.5}},
        {"normalTexture": {"index": 0, "texCoord": 1, "scale": 2.0}}
    ]);
    let bytes = gltf_fixture::glb(root, bin);
    let report = inspect_gltf(&bytes, FILE).unwrap();
    assert_eq!(
        report.warnings,
        ["Material1 normal texture uses texture coordinates 1; only set 0 is supported."]
    );
    let reader = MemoryReader::default();
    reader.insert(FILE, bytes).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let mapped = server
        .load::<MaterialFile>(&format!("{FILE}#Material0"))
        .unwrap();
    let skipped = server
        .load::<MaterialFile>(&format!("{FILE}#Material1"))
        .unwrap();
    server.poll();
    let materials = server.assets::<MaterialFile>();
    let mapped = materials.get(mapped).unwrap();
    assert_eq!(
        mapped
            .normal_texture
            .as_ref()
            .and_then(phi_scene::TextureFileLink::image_path)
            .map(ToString::to_string),
        Some(format!("{FILE}#Texture0"))
    );
    assert_eq!(mapped.normal_scale, -0.5);
    let skipped = materials.get(skipped).unwrap();
    assert_eq!(skipped.normal_texture, None);
    assert_eq!(skipped.normal_scale, 1.0);
}
