use phi_scene::SceneDocument;
use serde_json::json;

#[test]
fn a_scene_reads_and_writes_instance_nodes_among_entity_nodes() {
    let nodes = json!([
        { "prefab": "prefabs/room.pfb", "name": "First room" },
        { "name": "Group", "children": [
            { "name": "Beacon" },
            { "prefab": "prefabs/door.pfb", "transform2d": { "z": 3.0 } }
        ] }
    ]);
    let scene = serde_json::from_value::<SceneDocument>(json!({
        "version": 4,
        "entities": nodes
    }))
    .expect("a scene can place a prefab next to an entity");
    let encoded = serde_json::to_value(scene).unwrap();
    assert_eq!(encoded["version"], 8);
    assert_eq!(encoded["entities"], nodes);
}
