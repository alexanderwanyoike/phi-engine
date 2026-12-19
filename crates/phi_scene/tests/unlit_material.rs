use phi_core::World;
use phi_scene::{export_scene, load_scene_into_world, MaterialFile, SceneDocument};
use serde_json::{json, Value};

fn mesh(material: &Value) -> Value {
    json!({ "shape": "cube", "material": material, "visible": true })
}

#[test]
fn an_unlit_material_survives_a_scene_round_trip_and_a_lit_one_leaves_unlit_out() {
    let lit = serde_json::to_value(MaterialFile::default()).unwrap();
    let mut unlit = lit.clone();
    unlit["unlit"] = json!(true);
    let document = serde_json::from_value::<SceneDocument>(json!({
        "version": 22,
        "entities": [
            { "name": "Disk", "mesh3d": mesh(&unlit) },
            { "name": "Wall", "mesh3d": mesh(&lit) }
        ]
    }));
    assert!(
        document.is_ok(),
        "the scene does not load: {:?}",
        document.as_ref().err().map(ToString::to_string)
    );
    let mut world = World::new();
    load_scene_into_world(&mut world, &document.unwrap()).unwrap();
    let exported = serde_json::to_value(export_scene(&world).unwrap()).unwrap();

    assert_eq!(exported["entities"][0]["mesh3d"], mesh(&unlit));
    assert_eq!(exported["entities"][1]["mesh3d"], mesh(&lit));
    assert!(lit.get("unlit").is_none());
}
