use phi_core::{App, Name, Transform2D};
use phi_mcp::McpServer;
use phi_rpc::ProjectFolder;
use phi_scene::{RenderTextureSize, RenderTextures, TextureCamera2D};
use serde_json::{json, Value};

fn call(server: &mut McpServer, app: &mut App, tool: &str, arguments: Value) -> Value {
    server
        .handle_message(
            app,
            json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": {"name": tool, "arguments": arguments}
            }),
        )
        .unwrap()
}

fn payload(response: Value) -> Value {
    assert_eq!(response["result"]["isError"], false, "{response}");
    serde_json::from_str(response["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}

#[test]
fn agents_list_and_capture_a_named_texture_with_the_mcp_tools() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("mcp_texture_capture_{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut server = McpServer::new(80, 60, ProjectFolder::new(&folder));
    let mut app = App::new();
    let textures =
        RenderTextures::new([("map".to_owned(), RenderTextureSize::Scale(0.5))].into()).unwrap();
    let target = textures.get("map").unwrap().0;
    app.insert_resource(textures);
    let camera = app.world.spawn();
    app.world
        .insert_component(camera, Name("Map camera".to_owned()));
    app.world.insert_component(camera, Transform2D::default());
    app.world
        .insert_component(camera, TextureCamera2D::new(target));

    let tools = server
        .handle_message(
            &mut app,
            json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        )
        .unwrap();
    let tools = tools["result"]["tools"].as_array().unwrap();
    let list = tools
        .iter()
        .find(|tool| tool["name"] == "render_textures")
        .unwrap();
    assert_eq!(list["inputSchema"]["properties"], json!({}));
    assert_eq!(list["inputSchema"]["additionalProperties"], false);
    let capture = tools
        .iter()
        .find(|tool| tool["name"] == "render_capture_viewport")
        .unwrap();
    assert_eq!(
        capture["inputSchema"]["properties"]["render_texture"]["type"],
        "string"
    );

    let level = payload(call(
        &mut server,
        &mut app,
        "render_level",
        json!({"level":"standard"}),
    ));
    assert_eq!(level["level"], "standard");
    let list = payload(call(&mut server, &mut app, "render_textures", json!({})));
    assert_eq!(
        list["textures"],
        json!([{"name":"map","width":40,"height":30,"drawn":true,"cameras":[
            {"id":camera.to_u64(),"name":"Map camera","order":0,"kind":"2d","active":true,"state":"drawing"}
        ]}])
    );
    let capture = payload(call(
        &mut server,
        &mut app,
        "render_capture_viewport",
        json!({"render_texture":"map","file_name":"map.png"}),
    ));
    assert_eq!(capture["render_texture"], "map");
    assert_eq!(capture["width"], 40);
    assert_eq!(capture["height"], 30);
    let file = std::fs::read(capture["saved_path"].as_str().unwrap()).unwrap();
    assert!(file.starts_with(b"\x89PNG\r\n\x1a\n"));

    let named = payload(call(
        &mut server,
        &mut app,
        "render_capture_viewport",
        json!({"render_texture":"map"}),
    ));
    assert_eq!(named["saved_path"], capture["saved_path"]);
    assert!(!folder.join(".phi/captures/viewport.png").exists());

    let unknown = call(
        &mut server,
        &mut app,
        "render_capture_viewport",
        json!({"render_texture":"other"}),
    );
    assert_eq!(unknown["result"]["isError"], true);
    assert!(unknown["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("map"));
    let level = payload(call(
        &mut server,
        &mut app,
        "render_level",
        json!({"level":"basic"}),
    ));
    assert_eq!(level["level"], "basic");
    let basic = call(
        &mut server,
        &mut app,
        "render_capture_viewport",
        json!({"render_texture":"map"}),
    );
    assert_eq!(basic["result"]["isError"], true);
    assert_eq!(
        basic["result"]["content"][0]["text"],
        "Basic does not draw render textures"
    );
    assert!(!folder.join(".phi/captures/viewport.png").exists());

    let wrong = call(
        &mut server,
        &mut app,
        "render_textures",
        json!({"extra":true}),
    );
    assert_eq!(wrong["error"]["code"], -32602);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_texture_named_viewport_needs_its_own_capture_name() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("mcp_viewport_name_{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut server = McpServer::new(80, 60, ProjectFolder::new(&folder));
    let mut app = App::new();
    payload(call(
        &mut server,
        &mut app,
        "render_level",
        json!({"level":"standard"}),
    ));
    let tool = "render_capture_viewport";
    let main = payload(call(&mut server, &mut app, tool, json!({})));
    let path = main["saved_path"].as_str().unwrap();
    let original = std::fs::read(path).unwrap();
    for name in ["viewport", "ViewPort"] {
        let textures =
            RenderTextures::new([(name.to_owned(), RenderTextureSize::Scale(0.5))].into()).unwrap();
        app.insert_resource(textures);
        let response = call(&mut server, &mut app, tool, json!({"render_texture":name}));
        assert_eq!(response["result"]["isError"], true, "{response}");
        assert!(response["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("file_name"));
        let named = payload(call(
            &mut server,
            &mut app,
            tool,
            json!({"render_texture":name,"file_name":"feed.png"}),
        ));
        assert!(named["saved_path"].as_str().unwrap().ends_with("feed.png"));
        assert_eq!(std::fs::read(path).unwrap(), original);
    }
    std::fs::remove_dir_all(folder).unwrap();
}
