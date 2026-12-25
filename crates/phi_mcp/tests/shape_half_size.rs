use phi_core::{App, Entity};
use phi_mcp::McpServer;
use phi_rpc::ProjectFolder;
use phi_scene::Sprite2D;
use serde_json::{json, Value};

fn call(mcp: &mut McpServer, app: &mut App, name: &str, arguments: Value) -> Value {
    mcp.handle_message(
        app,
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": {"name": name, "arguments": arguments}}),
    )
    .unwrap()
}

#[test]
fn an_agent_spawns_and_updates_a_shape_with_a_half_size() {
    let mut app = App::new();
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let spawned = call(
        &mut mcp,
        &mut app,
        "scene_spawn_entity",
        json!({"shape": "circle", "shape_half_size": 0.5}),
    );
    let text = spawned["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    let id = serde_json::from_str::<Value>(text).unwrap_or_default()["id"]
        .as_u64()
        .unwrap_or_else(|| panic!("{spawned}"));
    let half_size = |app: &App| {
        app.world
            .get_component::<Sprite2D>(Entity::from_u64(id))
            .unwrap()
            .shape_half_size
    };
    assert_eq!(half_size(&app), 0.5);

    let updated = call(
        &mut mcp,
        &mut app,
        "scene_update_entity",
        json!({"id": id, "shape_half_size": 2.0}),
    );
    assert!(updated["error"].is_null(), "{updated}");
    assert_eq!(half_size(&app), 2.0);
}
