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
                .is_some_and(|error| error.contains("needs a number from 0 to 1")),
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

#[test]
fn a_scene_names_the_field_and_the_value_of_a_bad_occlusion_strength() {
    let mut material = serde_json::to_value(MaterialFile::default()).unwrap();
    material["occlusion_strength"] = json!(1.5);
    let error = serde_json::from_value::<SceneDocument>(json!({
        "version": 22,
        "entities": [
            { "name": "Plain", "mesh3d": mesh(&serde_json::to_value(MaterialFile::default()).unwrap()) },
            { "name": "Shaded", "mesh3d": mesh(&material) }
        ]
    }))
    .err()
    .map(|error| error.to_string());

    assert_eq!(
        error.as_deref(),
        Some(
            "entities[1].mesh3d.material.occlusion_strength: needs a number from 0 to 1, such as 1. It is 1.5"
        )
    );
}

#[test]
fn a_scene_refuses_a_normal_scale_that_is_not_finite_and_keeps_a_negative_one() {
    let plain = serde_json::to_value(MaterialFile::default()).unwrap();
    let mut bumped = plain.clone();
    // JSON has no infinity, so a number beyond the f32 range gives one.
    bumped["normal_scale"] = json!(1e300);
    let error = serde_json::from_value::<SceneDocument>(json!({
        "version": 22,
        "entities": [{ "name": "Plain", "mesh3d": mesh(&plain) }, { "name": "Bumped", "mesh3d": mesh(&bumped) }]
    }))
    .err()
    .map(|error| error.to_string());
    assert_eq!(
        error.as_deref(),
        Some(
            "entities[1].mesh3d.material.normal_scale: needs a finite number, such as 1. It is inf"
        )
    );

    bumped["normal_scale"] = json!(-0.5);
    assert_eq!(
        serde_json::from_value::<MaterialFile>(bumped)
            .unwrap()
            .normal_scale,
        -0.5
    );
    assert!(plain.get("normal_scale").is_none());
}
