//! Tests that a program or web page without permission cannot control a game.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::thread;
use std::time::Duration;

use phi_core::App;
use phi_rpc::{CaptureFolder, RpcDispatcher, RpcTcpServer};
use phi_scene::ScenePlugin;

/// Sends the text to a new server, and returns the app after the server closes the connection or
/// stops sending data.
fn send_to_server(text: String) -> App {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    let captures = CaptureFolder::new(env!("CARGO_TARGET_TMPDIR"));
    let mut server = RpcTcpServer::start(RpcDispatcher::new(64, 64, captures)).unwrap();
    let addr = server.session().addr;

    let sender = thread::spawn(move || {
        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        stream.write_all(text.as_bytes()).unwrap();
        // The server can close the connection before it reads all the text. That is not an error.
        let _ = stream.read_to_end(&mut Vec::new());
    });
    while !sender.is_finished() {
        server.poll(&mut app);
        thread::sleep(Duration::from_millis(2));
    }
    sender.join().unwrap();
    app
}

#[test]
fn a_web_request_does_not_write_a_file() {
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("web_request.png");
    let _ = std::fs::remove_file(&file);
    let body = format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"render.capture","params":{{"output_path":{file:?}}}}}"#
    );
    send_to_server(format!(
        "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: https://example.com\r\nContent-Length: {}\r\n\r\n{body}\n",
        body.len() + 1
    ));
    assert!(!file.exists(), "a web request wrote {}", file.display());
}

const SPAWN: &str = r#"{"jsonrpc":"2.0","id":2,"method":"scene.spawn","params":{}}"#;

#[test]
fn a_command_without_the_token_has_no_effect() {
    let app = send_to_server(format!("{SPAWN}\n"));
    assert_eq!(app.world.entity_count(), 0);
}

#[test]
fn a_command_after_an_incorrect_token_has_no_effect() {
    let login = r#"{"jsonrpc":"2.0","id":1,"method":"session.authenticate","params":{"token":"incorrect"}}"#;
    let app = send_to_server(format!("{login}\n{SPAWN}\n"));
    assert_eq!(app.world.entity_count(), 0);
}
