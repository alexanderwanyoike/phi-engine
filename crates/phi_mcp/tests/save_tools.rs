//! Tests the MCP tools for the saves. The saves are in memory.

use phi_core::App;
use phi_mcp::McpServer;
use phi_rpc::{ProjectFolder, INVALID_PARAMS};
use serde_json::{json, Value};

struct Agent {
    app: App,
    mcp: McpServer,
}

impl Agent {
    fn new() -> Self {
        Self {
            app: App::new(),
            mcp: McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir())),
        }
    }

    fn send(&mut self, method: &str, params: Value) -> Value {
        let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        self.mcp.handle_message(&mut self.app, message).unwrap()
    }

    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        self.send(
            "tools/call",
            json!({ "name": tool, "arguments": arguments }),
        )
    }
}

#[test]
fn the_save_tools_write_read_list_and_delete() {
    let mut agent = Agent::new();
    let save = json!({ "file": "progress", "slot": "pip", "version": 2, "data": { "level": 7 } });
    let slot = json!({ "file": "progress", "slot": "pip" });

    for (tool, arguments, expected) in [
        ("saves_write", save, "saved"),
        ("saves_read", slot.clone(), "level"),
        ("saves_list", json!({}), "progress"),
        ("saves_delete", slot, "new"),
    ] {
        let reply = agent.call(tool, arguments);
        assert_eq!(reply.get("error"), None, "{reply}");
        assert_ne!(reply["result"]["isError"], true, "{reply}");
        assert!(reply["result"].to_string().contains(expected), "{reply}");
    }
}

#[test]
fn the_save_tool_schemas_accept_only_the_documented_fields() {
    let mut agent = Agent::new();
    let list = agent.send("tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().unwrap();
    for (tool, required, fields) in [
        ("saves_list", Value::Null, vec![]),
        ("saves_read", json!(["file"]), vec!["file", "slot"]),
        (
            "saves_write",
            json!(["file", "version", "data"]),
            vec!["data", "file", "slot", "version"],
        ),
        ("saves_delete", json!(["file"]), vec!["file", "slot"]),
    ] {
        let schema = tools.iter().find(|found| found["name"] == tool);
        let schema = &schema.unwrap_or_else(|| panic!("no tool {tool}"))["inputSchema"];
        assert_eq!(schema["additionalProperties"], false);
        assert_eq!(schema["required"], required, "{tool}");
        let mut names: Vec<_> = schema["properties"].as_object().unwrap().keys().collect();
        names.sort();
        assert_eq!(names, fields, "{tool}");
        let reply = agent.call(tool, json!({ "file": "progress", "typo": 1 }));
        assert_eq!(reply["error"]["code"], INVALID_PARAMS, "{reply}");
    }
}
