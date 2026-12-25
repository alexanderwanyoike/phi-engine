//! Thin Model Context Protocol (MCP) JSON-RPC 2.0 adapter layered cleanly over `phi_rpc`.
//!
//! Can run either:
//! - **Embedded** against a headless `phi_core::App` (`McpServer::new(...)`), or
//! - **Attached** to an already-running windowed Phi Engine instance over local TCP
//!   (`McpProxy::connect(&session)`).

use std::io::{self, BufRead, Write};

use phi_core::App;
use phi_rpc::{ProjectFolder, RpcClient, RpcClientError, RpcDispatcher, RpcSession};
use serde_json::{json, Value};

pub use phi_rpc::map_tool_to_rpc_method;
use phi_rpc::{tool_definitions, validate_rpc_params, RpcErrorObject, INVALID_PARAMS};

fn handle_protocol_envelope<F>(msg: Value, mut call_rpc: F) -> Option<Value>
where
    F: FnMut(&str, Value) -> Result<Value, RpcErrorObject>,
{
    let id = msg.get("id")?.clone();
    let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));

    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": "2024-11-05",
            "serverInfo": {
                "name": "phi-engine-mcp",
                "version": env!("CARGO_PKG_VERSION"),
            },
            "capabilities": { "tools": {} }
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tool_definitions() })),
        "tools/call" => {
            let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let outcome = match map_tool_to_rpc_method(tool_name) {
                Some(rpc_method) => {
                    validate_rpc_params(rpc_method, &args).and_then(|()| call_rpc(rpc_method, args))
                }
                None => Err(RpcErrorObject {
                    code: -32000,
                    message: format!("unknown MCP tool: {tool_name}"),
                }),
            };
            match outcome {
                Ok(payload) => Ok(json!({
                    "content": [{
                        "type": "text",
                        "text": serde_json::to_string_pretty(&payload).unwrap_or_default()
                    }],
                    "isError": false
                })),
                Err(error) if error.code == INVALID_PARAMS => Err((error.code, error.message)),
                Err(error) => Ok(json!({
                    "content": [{ "type": "text", "text": error.message }],
                    "isError": true
                })),
            }
        }
        _ => Err((-32601, format!("Method not found: {method}"))),
    };

    Some(match result {
        Ok(res) => json!({ "jsonrpc": "2.0", "id": id, "result": res }),
        Err((code, message)) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": code, "message": message }
        }),
    })
}

/// The message of one line of stdin, or the error reply to the line, if the line gets one. The
/// stdio server keeps reading after an error.
fn read_message(line: &str) -> Result<Value, Option<Value>> {
    phi_json::parse(line.as_bytes()).map_err(|error| {
        match phi_rpc::refusal(line.as_bytes(), &error) {
            phi_rpc::Refusal::Params {
                notification: true, ..
            } => None,
            refusal => Some(json!(refusal.into_reply())),
        }
    })
}

fn run_stdio_loop<F>(mut on_message: F) -> io::Result<()>
where
    F: FnMut(Value) -> Option<Value>,
{
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let reply = match read_message(trimmed) {
            Ok(msg) => on_message(msg),
            Err(reply) => reply,
        };
        if let Some(resp) = reply {
            writeln!(stdout, "{resp}")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

/// Embedded headless MCP server directly invoking `phi_rpc::RpcDispatcher`.
pub struct McpServer {
    dispatcher: RpcDispatcher,
}

impl McpServer {
    pub fn new(render_width: u32, render_height: u32, project: ProjectFolder) -> Self {
        Self {
            dispatcher: RpcDispatcher::new(render_width, render_height, project),
        }
    }

    pub fn handle_message(&mut self, app: &mut App, msg: Value) -> Option<Value> {
        handle_protocol_envelope(msg, |rpc_method, args| {
            self.dispatcher.dispatch_with_code(app, rpc_method, args)
        })
    }

    pub fn run_stdio(&mut self, app: &mut App) -> io::Result<()> {
        run_stdio_loop(|msg| self.handle_message(app, msg))
    }
}

/// Stateless MCP-to-RPC proxy attaching an AI host directly to a live windowed Phi Engine instance.
pub struct McpProxy {
    client: RpcClient,
}

impl McpProxy {
    pub fn connect(session: &RpcSession) -> Result<Self, RpcClientError> {
        Ok(Self {
            client: RpcClient::connect(session)?,
        })
    }

    pub fn handle_message(&mut self, msg: Value) -> Option<Value> {
        handle_protocol_envelope(msg, |rpc_method, args| {
            self.client
                .call(rpc_method, args)
                .map_err(|error| match error {
                    RpcClientError::Remote {
                        code: INVALID_PARAMS,
                        message,
                    } => RpcErrorObject {
                        code: INVALID_PARAMS,
                        message,
                    },
                    error => RpcErrorObject {
                        code: -32000,
                        message: error.to_string(),
                    },
                })
        })
    }

    pub fn run_stdio(&mut self) -> io::Result<()> {
        run_stdio_loop(|msg| self.handle_message(msg))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phi_input::InputPlugin;
    use phi_scene::ScenePlugin;

    fn call_tool(mcp: &mut McpServer, app: &mut App, name: &str, arguments: Value) -> Value {
        mcp.handle_message(
            app,
            json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": {"name": name, "arguments": arguments}
            }),
        )
        .unwrap()
    }

    #[test]
    fn a_line_with_a_key_two_times_gets_the_codes_of_the_rpc_port_and_the_path() {
        let params = read_message(
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"a","name":"b"}}"#,
        )
        .expect_err("a key two times in params is an error")
        .expect("a request gets a reply");
        assert_eq!(params["id"], 4);
        assert_eq!(params["error"]["code"], -32602);
        let message = params["error"]["message"].as_str().unwrap();
        assert!(
            message.contains(r#"params.name: the object has the key "name" two times"#),
            "{message}"
        );
        let request = read_message(r#"{"jsonrpc":"2.0","id":4,"id":5,"method":"tools/list"}"#)
            .expect_err("a key two times in the request is an error")
            .expect("a request gets a reply");
        assert_eq!(request["error"]["code"], -32600);
        let message = request["error"]["message"].as_str().unwrap();
        assert!(
            message.contains(r#"id: the object has the key "id" two times"#),
            "{message}"
        );
    }

    #[test]
    fn a_notification_with_a_key_two_times_in_params_gets_no_reply() {
        let reply = read_message(
            r#"{"jsonrpc":"2.0","method":"notifications/initialized","params":{"a":1,"a":2}}"#,
        )
        .expect_err("a key two times in params is an error");
        assert_eq!(reply, None);
    }

    #[test]
    fn a_line_that_is_not_json_gets_the_parse_error_code() {
        for line in [
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"x":tru}}"#,
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"x":1"#,
        ] {
            let reply = read_message(line)
                .expect_err("the line is not JSON")
                .expect("a line that is not JSON gets a reply");
            assert_eq!(reply["error"]["code"], -32700, "{line}: {reply}");
        }
    }

    #[test]
    fn an_unknown_step_argument_does_not_advance_the_game() {
        let mut app = App::new();
        let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
        let response = call_tool(
            &mut mcp,
            &mut app,
            "playtest_step_frames",
            json!({"frames": 20}),
        );
        assert_eq!(response["error"]["code"], -32602, "{response}");
        let message = response["error"]["message"].as_str().unwrap();
        assert!(
            message.contains("frames") && message.contains("count"),
            "{message}"
        );
        let result = call_tool(
            &mut mcp,
            &mut app,
            "playtest_step_frames",
            json!({"count": 2}),
        );
        let result: Value =
            serde_json::from_str(result["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(result["stepped"], 2);
        assert_eq!(result["frame"], 2);
    }

    #[test]
    fn every_tool_refuses_an_unknown_argument_before_it_calls_rpc() {
        for tool in tool_definitions().as_array().unwrap() {
            let name = tool["name"].as_str().unwrap();
            let response = handle_protocol_envelope(
                json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                    "params": {"name": name, "arguments": {"unlisted_argument": true}}}),
                |_, _| panic!("{name} called RPC with an unlisted argument"),
            )
            .unwrap();
            assert_eq!(response["error"]["code"], -32602, "{name}: {response}");
            assert!(
                response["error"]["message"]
                    .as_str()
                    .unwrap()
                    .contains("unlisted_argument"),
                "{name}: {response}"
            );
            assert_eq!(tool["inputSchema"]["additionalProperties"], false, "{name}");
        }
    }

    #[test]
    fn a_step_outside_the_schema_range_does_not_advance_the_game() {
        let mut app = App::new();
        let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
        for count in [0, 12000, 4_294_967_296_u64] {
            let response = call_tool(
                &mut mcp,
                &mut app,
                "playtest_step_frames",
                json!({"count": count}),
            );
            assert_eq!(response["error"]["code"], -32602, "{response}");
            let message = response["error"]["message"].as_str().unwrap();
            assert!(
                message.contains("count") && message.contains("1") && message.contains("3600"),
                "{message}"
            );
        }
        let result = call_tool(
            &mut mcp,
            &mut app,
            "playtest_step_frames",
            json!({"count": 2}),
        );
        let result: Value =
            serde_json::from_str(result["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(result["frame"], 2);
    }

    #[test]
    fn playtest_input_describes_two_mouse_movement_values() {
        assert_eq!(
            map_tool_to_rpc_method("playtest_inject_input"),
            Some("playtest.input")
        );
        let tools = tool_definitions();
        let tool = tools
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "playtest_inject_input")
            .unwrap();
        let delta = &tool["inputSchema"]["properties"]["mouse_delta"];
        assert_eq!(delta["type"], "array");
        assert_eq!(delta["items"]["type"], "number");
        assert_eq!(delta["minItems"], 2);
        assert_eq!(delta["maxItems"], 2);
    }

    #[test]
    fn the_tool_list_advertises_scene_load_file() {
        let response = handle_protocol_envelope(
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
            |_, _| panic!("tools/list must not call RPC"),
        )
        .unwrap();
        let tool = response["result"]["tools"]
            .as_array()
            .expect("tool list")
            .iter()
            .find(|tool| tool["name"] == "scene_load_file")
            .expect("tools/list has scene_load_file");
        assert_eq!(
            map_tool_to_rpc_method("scene_load_file"),
            Some("scene.load")
        );
        assert!(tool["description"].as_str().unwrap().contains(".scn"));
        assert_eq!(tool["inputSchema"]["type"], "object");
        assert_eq!(tool["inputSchema"]["required"], json!(["path"]));
        assert_eq!(tool["inputSchema"]["properties"]["path"]["type"], "string");
        assert_eq!(tool["inputSchema"]["additionalProperties"], false);
    }

    #[test]
    fn render_stats_tool_uses_the_rpc_method() {
        assert_eq!(map_tool_to_rpc_method("render_stats"), Some("render.stats"));
        let tools = tool_definitions();
        let tool = tools
            .as_array()
            .expect("tool list")
            .iter()
            .find(|tool| tool["name"] == "render_stats")
            .expect("tools/list has render_stats");
        assert_eq!(tool["inputSchema"]["properties"], json!({}));
    }

    #[test]
    fn the_post_process_tool_lists_tonemap_choices() {
        let tools = tool_definitions();
        let tool = tools
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "render_set_post_process")
            .unwrap();
        assert_eq!(
            tool["inputSchema"]["properties"]["tonemap"]["enum"],
            json!(["aces", "pbr_neutral", "tony_mc_mapface"])
        );
        assert_eq!(tool["inputSchema"]["additionalProperties"], false);
    }

    #[test]
    fn the_post_process_tool_requires_non_negative_vignette_strength() {
        let tools = tool_definitions();
        let tool = tools
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "render_set_post_process")
            .unwrap();
        let schema = &tool["inputSchema"]["properties"]["vignette"];
        assert_eq!(schema["type"], "number");
        assert_eq!(schema["minimum"], 0);
    }

    #[test]
    fn spot_light_tools_use_the_scene_rpc_methods() {
        for (name, method) in [
            ("scene_spawn_spot_light", "scene.spawn_spot_light"),
            ("scene_set_spot_light", "scene.set_spot_light"),
        ] {
            assert_eq!(map_tool_to_rpc_method(name), Some(method));
            let tools = tool_definitions();
            let tool = tools
                .as_array()
                .unwrap()
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap();
            assert!(tool["inputSchema"]["required"]
                .as_array()
                .unwrap()
                .contains(&json!("light")));
            assert_eq!(
                tool["inputSchema"]["properties"]["light"]["properties"]["shadows"]["type"],
                "boolean"
            );
            for field in ["shadow_depth_bias", "shadow_normal_bias"] {
                assert_eq!(
                    tool["inputSchema"]["properties"]["light"]["properties"][field]["type"],
                    "number"
                );
            }
            let layers =
                &tool["inputSchema"]["properties"]["light"]["properties"]["shadow_caster_layers"];
            assert_eq!(layers["oneOf"][0]["const"], "all");
            assert_eq!(layers["oneOf"][1]["items"]["type"], "string");
        }
    }

    #[test]
    fn graphics_tools_map_to_rpc_and_describe_the_settings() {
        assert_eq!(
            map_tool_to_rpc_method("render_graphics"),
            Some("render.graphics")
        );
        assert_eq!(
            map_tool_to_rpc_method("render_set_graphics"),
            Some("render.set_graphics")
        );

        let tools = tool_definitions();
        let tools = tools.as_array().unwrap();
        let get = tools
            .iter()
            .find(|tool| tool["name"] == "render_graphics")
            .unwrap();
        assert_eq!(get["inputSchema"]["properties"], json!({}));
        let set = tools
            .iter()
            .find(|tool| tool["name"] == "render_set_graphics")
            .unwrap();
        assert_eq!(
            set["inputSchema"]["properties"]["msaa"]["enum"],
            json!([1, 4])
        );
        assert_eq!(
            set["inputSchema"]["properties"].as_object().unwrap().len(),
            7
        );
        assert_eq!(set["inputSchema"]["additionalProperties"], false);
        assert_eq!(
            set["inputSchema"]["properties"]["shadow_atlas_size"]["enum"],
            json!([0, 256, 512, 1024, 2048, 4096])
        );
        for field in ["max_shadowed_point_lights", "max_shadowed_spot_lights"] {
            assert_eq!(set["inputSchema"]["properties"][field]["maximum"], 8);
        }
    }

    #[test]
    fn the_display_tool_changes_the_display_settings() {
        assert_eq!(
            map_tool_to_rpc_method("render_set_display"),
            Some("render.set_display")
        );
        let tools = tool_definitions();
        let tool = tools
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "render_set_display")
            .expect("tools/list has render_set_display");
        assert_eq!(tool["inputSchema"]["additionalProperties"], false);
    }

    #[test]
    fn the_environment_tool_changes_the_environment() {
        assert_eq!(
            map_tool_to_rpc_method("render_set_environment"),
            Some("render.environment")
        );
        let tools = tool_definitions();
        let tool = tools
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "render_set_environment")
            .expect("tools/list has render_set_environment");
        let properties = tool["inputSchema"]["properties"].as_object().unwrap();
        // The order of the keys depends on the preserve_order feature of serde_json.
        let mut names: Vec<&str> = properties.keys().map(String::as_str).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                "fog_color",
                "fog_density",
                "ground_ambient",
                "sky",
                "sky_ambient",
                "sky_horizon",
                "sky_horizon_glow",
                "sky_light_file",
                "sky_light_intensity",
                "sky_light_rotation",
                "sky_turn",
                "sky_zenith"
            ]
        );
        assert_eq!(tool["inputSchema"]["additionalProperties"], false);
    }

    #[test]
    fn the_display_tool_gives_the_window_modes() {
        let tools = tool_definitions();
        let tool = tools
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "render_set_display")
            .unwrap();

        assert_eq!(
            tool["inputSchema"]["properties"]["window_mode"]["enum"],
            json!(["windowed", "borderless", "fullscreen"])
        );
    }

    #[test]
    fn mcp_adapter_delegates_cleanly_to_rpc_dispatcher() {
        let mut app = App::new();
        app.add_plugin(ScenePlugin)
            .add_plugin(InputPlugin::default());
        let mut mcp = McpServer::new(320, 180, ProjectFolder::new(std::env::temp_dir()));

        let init = mcp
            .handle_message(
                &mut app,
                json!({"jsonrpc":"2.0","id":1,"method":"initialize"}),
            )
            .unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "phi-engine-mcp");

        let spawn = mcp
            .handle_message(
                &mut app,
                json!({
                    "jsonrpc": "2.0",
                    "id": 2,
                    "method": "tools/call",
                    "params": {
                        "name": "scene_spawn_entity",
                        "arguments": {
                            "name": "mcp_orb",
                            "x": 0.0,
                            "y": 0.0,
                            "scale_x": 2.0,
                            "scale_y": 2.0,
                            "color": [1.0, 0.15, 0.7, 1.0],
                            "emissive": 3.5,
                            "shape": "ring"
                        }
                    }
                }),
            )
            .unwrap();
        assert_eq!(spawn["result"]["isError"], false);
        assert_eq!(app.world.entity_count(), 1);
    }
}
