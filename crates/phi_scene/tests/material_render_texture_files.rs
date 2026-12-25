use phi_core::World;
use phi_scene::{
    export_scene, load_scene_into_world, MaterialFile, PrefabDocument, PrefabLibrary,
    RenderTextureSize, RenderTextures, SceneDocument,
};
use serde_json::{json, Value};

fn mesh(name: &str) -> Value {
    let mut material = serde_json::to_value(MaterialFile::default()).unwrap();
    material["base_color_texture"] = json!({"render_texture": name});
    material["emissive_texture"] = json!({"render_texture": "view"});
    material["texture_mapping"] = json!("screen");
    json!({"shape": "cube", "material": material, "visible": true})
}

fn textures() -> RenderTextures {
    RenderTextures::new(
        [
            ("view".to_owned(), RenderTextureSize::Pixels(32, 32)),
            ("other".to_owned(), RenderTextureSize::Scale(0.5)),
        ]
        .into(),
    )
    .unwrap()
}

#[test]
fn render_texture_materials_load_and_export_by_name_without_asset_paths() {
    let prefab = serde_json::from_value::<PrefabDocument>(json!({
        "version": 19, "root": {"name": "Window", "mesh3d": mesh("other")}
    }))
    .unwrap();
    let library = PrefabLibrary::new([("prefabs/window.pfb".to_owned(), prefab)].into()).unwrap();
    let doc = serde_json::from_value::<SceneDocument>(json!({
        "version": 19, "entities": [
            {"name": "Screen", "mesh3d": mesh("view")},
            {"prefab": "prefabs/window.pfb"}
        ]
    }))
    .unwrap();
    assert!(doc
        .asset_paths(&library, &phi_scene::CollisionLayerNames::default())
        .unwrap()
        .is_empty());

    let mut world = World::new();
    world.insert_resource(library);
    world.insert_resource(textures());
    let ids = load_scene_into_world(&mut world, &doc).unwrap();
    assert_eq!(ids.len(), 2);
    let output = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    assert_eq!(output["entities"][0]["mesh3d"], mesh("view"));
    assert_eq!(output["entities"][1]["mesh3d"], mesh("other"));
}

#[test]
fn a_bad_material_render_texture_name_does_not_replace_the_scene() {
    let doc = serde_json::from_value::<SceneDocument>(json!({
        "version": 19, "entities": [
            {"name": "Screen", "mesh3d": mesh("missing")}
        ]
    }))
    .unwrap();

    let mut world = World::new();
    world.insert_resource(textures());
    let existing = world.spawn();
    let error = load_scene_into_world(&mut world, &doc)
        .unwrap_err()
        .to_string();
    for value in ["Screen", "base_color_texture", "missing", "view", "other"] {
        assert!(error.contains(value), "{value:?} missing from {error}");
    }
    assert!(world.is_alive(existing));
}

#[test]
fn a_mapping_defaults_to_mesh_and_wrong_render_texture_objects_fail() {
    let mut material = serde_json::to_value(MaterialFile::default()).unwrap();
    material["base_color_texture"] = json!({"render_texture": "view"});
    let file: MaterialFile = serde_json::from_value(material.clone()).unwrap();
    assert_eq!(serde_json::to_value(file).unwrap(), material);

    material["texture_mapping"] = json!("mesh");
    let file: MaterialFile = serde_json::from_value(material.clone()).unwrap();
    assert!(serde_json::to_value(file)
        .unwrap()
        .get("texture_mapping")
        .is_none());
    material["base_color_texture"] = json!({"render_texture": "view", "extra": 1});
    assert!(serde_json::from_value::<MaterialFile>(material).is_err());
}
