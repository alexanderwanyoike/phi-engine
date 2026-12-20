use phi_core::App;
use phi_mcp::McpServer;
use phi_rpc::ProjectFolder;
use phi_ui::UiFonts;
use serde_json::{json, Value};

#[test]
fn agents_list_the_font_faces_with_the_mcp_tool() {
    let mut server = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let mut app = App::new();
    app.world.insert_resource(UiFonts::new());

    let tools = server
        .handle_message(
            &mut app,
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
        )
        .unwrap();
    let tools = tools["result"]["tools"].as_array().unwrap();
    let list = tools
        .iter()
        .find(|tool| tool["name"] == "ui_list_fonts")
        .expect("the ui_list_fonts tool");
    assert_eq!(list["inputSchema"]["properties"], json!({}));
    assert_eq!(list["inputSchema"]["additionalProperties"], false);

    let response = server
        .handle_message(
            &mut app,
            json!({
                "jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": {"name": "ui_list_fonts", "arguments": {}}
            }),
        )
        .unwrap();
    assert_eq!(response["result"]["isError"], false, "{response}");
    let text = response["result"]["content"][0]["text"].as_str().unwrap();
    let listed: Value = serde_json::from_str(text).unwrap();
    let families: Vec<_> = listed["faces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|face| (face["family"].clone(), face["weight"].clone()))
        .collect();
    assert_eq!(
        families,
        [
            (json!("Hanken Grotesk"), json!(400)),
            (json!("Hanken Grotesk"), json!(600))
        ]
    );

    let extra = server
        .handle_message(
            &mut app,
            json!({
                "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": {"name": "ui_list_fonts", "arguments": {"path": "fonts/a.ttf"}}
            }),
        )
        .unwrap();
    assert_eq!(extra["error"]["code"], -32602, "{extra}");
}
