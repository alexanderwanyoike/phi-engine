use phi_core::World;
use phi_scene::{
    export_scene, load_scene_into_world, MaterialFile, RenderTextureSize, RenderTextures,
    SceneDocument,
};
use serde_json::{json, Value};

fn mesh(material: &Value) -> Value {
    json!({ "shape": "cube", "material": material, "visible": true })
}

#[test]
fn the_metal_rough_and_occlusion_maps_survive_a_scene_round_trip() {
    let plain = serde_json::to_value(MaterialFile::default()).unwrap();
    let mut mapped = plain.clone();
    mapped["metallic_roughness_texture"] = json!({ "render_texture": "packed" });
    mapped["occlusion_texture"] = json!({ "render_texture": "shade" });
    mapped["occlusion_strength"] = json!(0.25);
    let document: SceneDocument = serde_json::from_value(json!({
        "version": 22,
        "entities": [
            { "name": "Mapped", "mesh3d": mesh(&mapped) },
            { "name": "Plain", "mesh3d": mesh(&plain) }
        ]
    }))
    .unwrap();
    let mut world = World::new();
    let size = RenderTextureSize::Pixels(4, 4);
    world.insert_resource(
        RenderTextures::new([("packed".to_owned(), size), ("shade".to_owned(), size)].into())
            .unwrap(),
    );
    load_scene_into_world(&mut world, &document).unwrap();
    let exported = serde_json::to_value(export_scene(&world).unwrap()).unwrap();

    assert_eq!(exported["entities"][0]["mesh3d"], mesh(&mapped));
    assert_eq!(exported["entities"][1]["mesh3d"], mesh(&plain));
    assert!(plain.get("occlusion_strength").is_none());
}

#[test]
fn scene_and_wire_materials_refuse_an_occlusion_strength_outside_0_to_1() {
    let scene_value = serde_json::to_value(MaterialFile::default()).unwrap();
    let wire_value = serde_json::to_value(
        MaterialFile::default()
            .without_textures::<()>()
            .map_color(phi_core::Color::to_array),
    )
    .unwrap();
    for strength in [-0.1, 1.5] {
        let mut scene = scene_value.clone();
        let mut wire = wire_value.clone();
        scene["occlusion_strength"] = json!(strength);
        wire["occlusion_strength"] = json!(strength);
        let error = serde_json::from_value::<MaterialFile>(scene)
            .err()
            .map(|error| error.to_string());
        assert!(
            error
                .as_deref()
                .is_some_and(|error| error.contains("occlusion strength")),
            "{strength}: {error:?}"
        );
        assert!(
            serde_json::from_value::<phi_scene::Material<[f32; 4], ()>>(wire).is_err(),
            "{strength}"
        );
    }
    for strength in [0.0, 1.0] {
        let mut scene = scene_value.clone();
        scene["occlusion_strength"] = json!(strength);
        assert_eq!(
            serde_json::from_value::<MaterialFile>(scene)
                .unwrap()
                .occlusion_strength,
            strength
        );
    }
}
