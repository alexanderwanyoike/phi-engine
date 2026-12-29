//! The MCP tools of the physics queries give the answers of the RPC cases.

#[path = "../../phi_rpc/tests/physics_tools/cases.rs"]
mod cases;
#[path = "../../phi_rpc/tests/physics_tools/game.rs"]
mod game;
#[path = "../../phi_rpc/tests/physics_tools/project.rs"]
mod project;

use phi_core::App;
use phi_mcp::McpServer;
use phi_rpc::INVALID_PARAMS;
use serde_json::{json, Value};

struct Agent {
    app: App,
    mcp: McpServer,
}

impl Agent {
    fn new() -> Self {
        Self {
            app: game::game(),
            mcp: McpServer::new(64, 64, project::folder()),
        }
    }

    fn send(&mut self, method: &str, params: Value) -> Value {
        let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        self.mcp.handle_message(&mut self.app, message).unwrap()
    }

    fn call(&mut self, tool: &str, arguments: &Value) -> Value {
        self.send(
            "tools/call",
            json!({ "name": tool, "arguments": arguments }),
        )
    }

    /// The answer of a tool that must work.
    fn answer(&mut self, tool: &str, arguments: &Value) -> Value {
        let reply = self.call(tool, arguments);
        assert_eq!(reply["result"]["isError"], false, "{reply}");
        let text = reply["result"]["content"][0]["text"].as_str().unwrap();
        serde_json::from_str(text).unwrap()
    }
}

#[test]
fn the_physics_tools_give_the_answers_of_the_rpc_cases() {
    for case in cases::all() {
        let params = &case["params"];
        let mut agent = Agent::new();
        agent.answer("scene_load_file", &json!({ "path": case["scene"] }));
        let tool = case["method"].as_str().unwrap().replace('.', "_");
        cases::assert_same(&agent.answer(&tool, params), &case["answer"], params);
    }
}

#[test]
fn a_wrong_vector_gives_the_error_of_the_rpc() {
    let reply = Agent::new().call(
        "physics_overlap",
        &json!({ "dimension": "3d", "shape": { "sphere": {} }, "position": [0.0, 1.0] }),
    );
    let text = reply.to_string();
    assert!(text.contains(&INVALID_PARAMS.to_string()), "{text}");
    assert!(
        text.contains("physics.overlap with dimension 3d needs position with 3 numbers. It got 2."),
        "{text}"
    );
}

#[test]
fn the_physics_schemas_accept_only_the_documented_fields() {
    let list = Agent::new().send("tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().unwrap();
    let ray = ["dimension", "from", "direction", "max_distance"];
    for (name, required) in [
        ("physics_ray_cast", ray.to_vec()),
        (
            "physics_shape_cast",
            vec!["dimension", "shape", "from", "direction", "max_distance"],
        ),
        ("physics_overlap", vec!["dimension", "shape", "position"]),
    ] {
        let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
        let schema = tool["inputSchema"].as_object().unwrap();
        assert_eq!(schema["required"], json!(required), "{name}");
        assert_eq!(schema["additionalProperties"], false, "{name}");
        assert!(!schema.contains_key("oneOf"), "{name}");
        let mut expected = required;
        expected.extend(["mask", "exclude", "include_sensors"]);
        expected.sort_unstable();
        let mut properties: Vec<_> = schema["properties"].as_object().unwrap().keys().collect();
        properties.sort_unstable();
        assert_eq!(properties, expected, "{name}");
    }
}

#[test]
fn the_schemas_of_the_tools_that_change_the_physics_accept_only_the_documented_fields() {
    let list = Agent::new().send("tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().unwrap();
    for (name, required, expected) in [
        (
            "physics_apply_impulse",
            json!(["id", "impulse"]),
            vec!["at", "id", "impulse"],
        ),
        (
            "physics_set_body",
            json!(["id", "body"]),
            vec!["body", "id"],
        ),
        (
            "physics_set_collider",
            json!(["id", "dimension", "collider"]),
            vec!["collider", "dimension", "id"],
        ),
        (
            "physics_set_character_body",
            json!(["id", "character_body"]),
            vec!["character_body", "id"],
        ),
        (
            "physics_set_joint",
            json!(["id", "joint"]),
            vec!["id", "joint"],
        ),
        ("physics_settings", json!([]), vec![]),
        (
            "physics_set_settings",
            json!([]),
            vec!["debug_view", "gravity", "gravity_2d", "interpolation"],
        ),
    ] {
        let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
        let schema = &tool["inputSchema"];
        assert_eq!(schema["required"], required, "{name}");
        assert_eq!(schema["additionalProperties"], false, "{name}");
        let mut properties: Vec<_> = schema["properties"].as_object().unwrap().keys().collect();
        properties.sort_unstable();
        assert_eq!(properties, expected, "{name}");
    }
}

#[test]
fn the_character_body_tool_names_each_field_and_the_two_motion_modes() {
    let list = Agent::new().send("tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().unwrap();
    let tool = tools
        .iter()
        .find(|tool| tool["name"] == "physics_set_character_body")
        .unwrap();
    let text = tool["inputSchema"]["properties"]["character_body"]["description"]
        .as_str()
        .unwrap();
    let fields = serde_json::to_value(phi_scene::CharacterBody::default()).unwrap();
    for field in fields.as_object().unwrap().keys() {
        assert!(text.contains(field.as_str()), "{field}: {text}");
    }
    for mode in ["\"grounded\"", "\"floating\""] {
        assert!(text.contains(mode), "{mode}: {text}");
    }
}

#[test]
fn the_joint_tool_names_each_field_and_each_kind() {
    let list = Agent::new().send("tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().unwrap();
    let mut tools = tools.iter();
    let tool = tools.find(|tool| tool["name"] == "physics_set_joint");
    let joint = &tool.unwrap()["inputSchema"]["properties"]["joint"];
    let text = joint["description"].as_str().unwrap();
    for word in [
        "kind",
        "enabled",
        "anchor",
        "axis",
        "limits_degrees",
        "limits ",
        "swing_degrees",
        "twist_degrees",
        "rest",
        "fixed",
        "hinge",
        "ball",
        "slider",
    ] {
        assert!(text.contains(word), "{word}: {text}");
    }
}
