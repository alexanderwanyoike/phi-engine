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

/// Maps an MCP tool name cleanly to Phi Engine's native `phi_rpc` method name.
pub fn map_tool_to_rpc_method(tool_name: &str) -> Option<&'static str> {
    match tool_name {
        "engine_get_state" => Some("engine.state"),
        "scene_list_entities" => Some("scene.list"),
        "scene_spawn_entity" => Some("scene.spawn"),
        "scene_spawn_mesh3d" => Some("scene.spawn3d"),
        "scene_spawn_spot_light" => Some("scene.spawn_spot_light"),
        "scene_set_spot_light" => Some("scene.set_spot_light"),
        "scene_update_entity" => Some("scene.update"),
        "scene_set_shadow_markers" => Some("scene.set_shadow_markers"),
        "scene_despawn_entity" => Some("scene.despawn"),
        "scene_export_json" => Some("scene.export"),
        "scene_load_file" => Some("scene.load"),
        "render_set_post_process" => Some("render.post_process"),
        "render_set_environment" => Some("render.environment"),
        "render_set_display" => Some("render.set_display"),
        "render_graphics" => Some("render.graphics"),
        "render_set_graphics" => Some("render.set_graphics"),
        "render_level" => Some("render.level"),
        "render_stats" => Some("render.stats"),
        "render_capture_viewport" => Some("render.capture"),
        "playtest_inject_input" => Some("playtest.input"),
        "playtest_step_frames" => Some("playtest.step"),
        _ => None,
    }
}

fn handle_protocol_envelope<F>(msg: Value, mut call_rpc: F) -> Option<Value>
where
    F: FnMut(&str, Value) -> Result<Value, String>,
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
                Some(rpc_method) => call_rpc(rpc_method, args),
                None => Err(format!("unknown MCP tool: {tool_name}")),
            };
            match outcome {
                Ok(payload) => Ok(json!({
                    "content": [{
                        "type": "text",
                        "text": serde_json::to_string_pretty(&payload).unwrap_or_default()
                    }],
                    "isError": false
                })),
                Err(err_msg) => Ok(json!({
                    "content": [{ "type": "text", "text": err_msg }],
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
        let msg: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(err) => {
                let resp = json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": { "code": -32700, "message": format!("Parse error: {err}") }
                });
                writeln!(stdout, "{resp}")?;
                stdout.flush()?;
                continue;
            }
        };
        if let Some(resp) = on_message(msg) {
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
            self.dispatcher.dispatch(app, rpc_method, args)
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
                .map_err(|e| e.to_string())
        })
    }

    pub fn run_stdio(&mut self) -> io::Result<()> {
        run_stdio_loop(|msg| self.handle_message(msg))
    }
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "engine_get_state",
            "description": "Inspect live engine frame count, elapsed time, entity count, active plugins, cameras, and HDR bloom/color-grading settings.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "scene_list_entities",
            "description": "List all 2D and 3D entities in the live scene.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "scene_spawn_entity",
            "description": "Spawn a new glowing 2D SDF/sprite entity in the live scene.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "tag": { "type": "string" },
                    "x": { "type": "number" },
                    "y": { "type": "number" },
                    "z": { "type": "number" },
                    "rotation": { "type": "number" },
                    "scale_x": { "type": "number" },
                    "scale_y": { "type": "number" },
                    "color": { "type": "array", "items": { "type": "number" }, "minItems": 4, "maxItems": 4 },
                    "emissive": { "type": "number" },
                    "shape": { "type": "string", "enum": ["quad", "circle", "ring", "diamond", "triangle"] }
                }
            }
        },
        {
            "name": "scene_spawn_mesh3d",
            "description": "Spawn a 3D PBR mesh (cube, sphere, plane, cylinder, pyramid) with optional emissive bloom and point light.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "tag": { "type": "string" },
                    "position": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 },
                    "scale": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 },
                    "shape": { "type": "string", "enum": ["cube", "sphere", "plane", "cylinder", "pyramid"] },
                    "albedo": { "type": "array", "items": { "type": "number" }, "minItems": 4, "maxItems": 4 },
                    "metallic": { "type": "number" },
                    "roughness": { "type": "number" },
                    "emissive_strength": { "type": "number" },
                    "point_light_radius": { "type": "number" }
                }
            }
        },
        {
            "name": "scene_spawn_spot_light",
            "description": "Create a spot light that points along its local negative Z axis.",
            "inputSchema": {
                "type": "object",
                "required": ["light"],
                "properties": {
                    "name": { "type": "string" },
                    "tag": { "type": "string" },
                    "position": vec3_schema("Position in world units."),
                    "rotation": vec3_schema("XYZ Euler angles in radians."),
                    "light": spot_light_schema()
                },
                "additionalProperties": false
            }
        },
        {
            "name": "scene_set_spot_light",
            "description": "Set the spot light on an existing entity and optionally change its position or rotation.",
            "inputSchema": {
                "type": "object",
                "required": ["id", "light"],
                "properties": {
                    "id": { "type": "integer" },
                    "position": vec3_schema("Position in world units."),
                    "rotation": vec3_schema("XYZ Euler angles in radians."),
                    "light": spot_light_schema()
                },
                "additionalProperties": false
            }
        },
        {
            "name": "scene_set_shadow_markers",
            "description": "Add or remove a mesh shadow marker. True adds the marker and false removes it. A missing marker keeps its state.",
            "inputSchema": {
                "type": "object",
                "required": ["id", "patch"],
                "properties": {
                    "id": { "type": "integer" },
                    "patch": {
                        "type": "object",
                        "properties": {
                            "not_shadow_caster": { "type": "boolean" },
                            "not_shadow_receiver": { "type": "boolean" }
                        },
                        "additionalProperties": false
                    }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "scene_update_entity",
            "description": "Modify an existing 2D or 3D entity's transform, color, shape, visibility, or HDR emissive glow.",
            "inputSchema": {
                "type": "object",
                "required": ["id"],
                "properties": {
                    "id": { "type": "integer" },
                    "x": { "type": "number" },
                    "y": { "type": "number" },
                    "z": { "type": "number" },
                    "rotation": { "type": "number" },
                    "rotation3d": { "type": "array", "items": { "type": "number" }, "minItems": 4, "maxItems": 4 },
                    "scale_x": { "type": "number" },
                    "scale_y": { "type": "number" },
                    "color": { "type": "array", "items": { "type": "number" } },
                    "emissive": { "type": "number" },
                    "shape": { "type": "string", "enum": ["quad", "circle", "ring", "diamond", "triangle"] },
                    "visible": { "type": "boolean" }
                }
            }
        },
        {
            "name": "scene_despawn_entity",
            "description": "Remove an entity and all its descendants from the live scene by ID.",
            "inputSchema": {
                "type": "object",
                "required": ["id"],
                "properties": { "id": { "type": "integer" } }
            }
        },
        {
            "name": "scene_export_json",
            "description": "Export the active scene as a version 16 scene file. It keeps cameras, lighting, post-process settings and physics data. Each root has its children nested in order.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "scene_load_file",
            "description": "Load a scene file of the project into the live world. Use a relative .scn path without .., such as scenes/main.scn.",
            "inputSchema": {
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": { "type": "string", "description": "The project-relative .scn file path." }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "render_set_post_process",
            "description": "Live-tune HDR bloom, exposure, saturation, vibrance, contrast, tone mapping and vignette.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "tonemap": { "type": "string", "enum": ["aces", "pbr_neutral", "tony_mc_mapface"] },
                    "bloom_enabled": { "type": "boolean" },
                    "bloom_threshold": { "type": "number" },
                    "bloom_intensity": { "type": "number" },
                    "bloom_knee": { "type": "number" },
                    "exposure": { "type": "number" },
                    "saturation": { "type": "number" },
                    "vibrance": { "type": "number" },
                    "contrast": { "type": "number" },
                    "vignette": { "type": "number", "minimum": 0, "description": "Strength of edge darkening. Zero disables it." }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "render_set_environment",
            "description": "Change the sky, the ambient light and the fog of the 3D scene while the game runs. A colour is linear RGBA, for example {\"r\": 0.1, \"g\": 0.1, \"b\": 0.2, \"a\": 1.0}. A missing value keeps its setting. The result gives all the environment.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "sky_zenith": color_schema("The sky colour straight up."),
                    "sky_horizon": color_schema("The sky colour at the horizon."),
                    "sky_horizon_glow": color_schema("A band of light that the sky adds at the horizon. Black adds no band."),
                    "sky_light_intensity": { "type": "number", "minimum": 0, "description": "Intensity of procedural sky light. Zero keeps the legacy ambient light." },
                    "sky_light_rotation": { "type": "number", "description": "Tilt of the sky light about world X, in radians." },
                    "sky_ambient": color_schema("The ambient light from above."),
                    "ground_ambient": color_schema("The ambient light from below."),
                    "fog_color": color_schema("The colour of the fog. The alpha is the part of the colour that the fog gives to a surface at a very large distance."),
                    "fog_density": { "type": "number", "minimum": 0, "description": "How fast the fog increases with the distance from the camera, for each world unit. 0 gives no fog." }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "render_set_display",
            "description": "Change the display settings of the game window while the game runs: vsync, the frame limit and the window mode. A missing value keeps its setting. The result gives all the display settings. A game of phi run --mcp has no window, so the settings have no effect there.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "vsync": { "type": "boolean", "description": "True waits for each refresh of the display." },
                    "frame_limit": { "type": "integer", "minimum": 0, "description": "The largest number of frames in each second, 20 or more. 0 removes the limit." },
                    "window_mode": { "type": "string", "enum": ["windowed", "borderless", "fullscreen"], "description": "A window, a window with no frame that covers the display, or the display for the game only." }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "render_graphics",
            "description": "Read the requested graphics settings and the effective MSAA and FXAA settings of the game.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "render_set_graphics",
            "description": "Change graphics settings while the game runs. A missing value keeps its setting. MSAA, FXAA, shadow quality and atlas size take effect on Full and Standard.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "msaa": { "type": "integer", "enum": [1, 4] },
                    "fxaa": { "type": "boolean" },
                    "shadow_quality": { "type": "string", "enum": ["off", "low", "high"] },
                    "shadow_atlas_size": { "type": "integer", "enum": [0, 256, 512, 1024, 2048, 4096], "description": "Size in pixels. Zero selects the level default." },
                    "max_shadowed_point_lights": { "type": "integer", "minimum": 0, "maximum": 8, "description": "Zero selects the level default." },
                    "max_shadowed_spot_lights": { "type": "integer", "minimum": 0, "maximum": 8, "description": "Zero selects the level default." },
                    "ambient_occlusion": { "type": "string", "enum": ["off", "low", "medium", "high", "ultra"] }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "render_level",
            "description": "Get the current rendering level and adapter. Give a level to request a new maximum level.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "level": { "type": "string", "enum": ["auto", "full", "standard", "basic"] }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "render_stats",
            "description": "Get the current fps, CPU frame time, rendering level, GPU adapter and pipeline count.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "render_capture_viewport",
            "description": "Render the live scene to a PNG file in the project's .phi/captures folder.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "file_name": { "type": "string", "pattern": "^[A-Za-z0-9_-]+\\.png$", "default": "viewport.png" }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "playtest_inject_input",
            "description": "Set synthetic input for the actions and axes of phi.toml and the UI actions (ui_up, ui_down, ui_left, ui_right, ui_accept, ui_back, pause). Add mouse movement once to the next frame. The game reads it as device input. To press the focused menu button, set ui_accept to true, step one frame, set it to false, step one frame, and then clear, so that the devices control the action again. The result gives the input of the last frame.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "clear": { "type": "boolean", "description": "First remove synthetic actions and axes. Mouse movement that waits for the next frame stays." },
                    "actions": { "type": "object", "additionalProperties": { "type": "boolean" }, "description": "Action name to pressed (true) or released (false)." },
                    "axes": { "type": "object", "additionalProperties": { "type": "number" }, "description": "Axis name to a value. Phi clamps the value to -1 to 1." },
                    "mouse_delta": { "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 2, "description": "Mouse movement in pixels, with positive x right and positive y down. Added once to the next frame." }
                }
            }
        },
        {
            "name": "playtest_step_frames",
            "description": "Advance the game simulation deterministically by N frames.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "count": { "type": "integer", "minimum": 1, "maximum": 3600 },
                    "dt": { "type": "number" }
                }
            }
        }
    ])
}

fn vec3_schema(description: &str) -> Value {
    json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": description})
}

fn spot_light_schema() -> Value {
    json!({
        "type": "object",
        "required": ["color", "intensity", "range", "inner_angle", "outer_angle"],
        "properties": {
            "color": color_schema("The spot light color."),
            "intensity": {"type": "number"},
            "range": {"type": "number", "description": "Maximum distance in world units."},
            "inner_angle": {"type": "number", "description": "Fully lit cone half-angle in radians."},
            "outer_angle": {"type": "number", "description": "Outer cone half-angle in radians."},
            "shadows": {"type": "boolean", "description": "Cast shadows on Full and Standard; defaults to false."},
            "shadow_depth_bias": {"type": "number", "description": "Offset toward the spot light; defaults to 0.02."},
            "shadow_normal_bias": {"type": "number", "description": "Offset in texel diagonals along the normal; defaults to 1.8."}
        }
    })
}

/// The JSON schema of a linear RGBA `Color`.
fn color_schema(description: &str) -> Value {
    json!({
        "type": "object",
        "description": description,
        "required": ["r", "g", "b", "a"],
        "properties": {
            "r": { "type": "number" },
            "g": { "type": "number" },
            "b": { "type": "number" },
            "a": { "type": "number" }
        },
        "additionalProperties": false
    })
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
                "sky_ambient",
                "sky_horizon",
                "sky_horizon_glow",
                "sky_light_intensity",
                "sky_light_rotation",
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
