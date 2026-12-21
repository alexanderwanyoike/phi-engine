//! Tests that a program or web page without permission cannot control a game.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use phi_core::App;
use phi_rpc::{ProjectFolder, RpcClient, RpcDispatcher, RpcSession, RpcTcpServer};
use phi_scene::ScenePlugin;

/// Sends the text to a new server, and returns the app after the server closes the connection or
/// stops sending data.
fn send_to_server(text: String) -> App {
    send_to_server_with(|_| text)
}

/// Like `send_to_server`, but the text can use the session of the server.
fn send_to_server_with(text: impl FnOnce(&RpcSession) -> String) -> App {
    exchange_with_server(text).0
}

/// Like `send_to_server_with`, and also returns the replies of the server.
fn exchange_with_server(text: impl FnOnce(&RpcSession) -> String) -> (App, String) {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    let project = ProjectFolder::new(env!("CARGO_TARGET_TMPDIR"));
    let mut server = RpcTcpServer::start(RpcDispatcher::new(64, 64, project)).unwrap();
    let addr = server.session().addr;
    let text = text(server.session());

    let sender = thread::spawn(move || {
        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        stream.write_all(text.as_bytes()).unwrap();
        // The server can close the connection before it reads all the text. That is not an error.
        let mut replies = String::new();
        let _ = stream.read_to_string(&mut replies);
        replies
    });
    while !sender.is_finished() {
        server.poll(&mut app);
        thread::sleep(Duration::from_millis(2));
    }
    let replies = sender.join().unwrap();
    (app, replies)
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

#[test]
fn an_invalid_line_after_the_token_closes_the_connection() {
    let app = send_to_server_with(|session| {
        let token = serde_json::to_string(&session.token).unwrap();
        let login = format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"session.authenticate","params":{{"token":{token}}}}}"#
        );
        format!("{login}\n{SPAWN}\nPOST / HTTP/1.1\n{SPAWN}\n")
    });
    assert_eq!(app.world.entity_count(), 1);
}

fn idle_server() -> RpcTcpServer {
    let project = ProjectFolder::new(env!("CARGO_TARGET_TMPDIR"));
    RpcTcpServer::start(RpcDispatcher::new(64, 64, project)).unwrap()
}

/// Returns true if the server closed the connection.
fn is_closed(mut stream: &TcpStream, wait: Duration) -> bool {
    stream.set_read_timeout(Some(wait)).unwrap();
    match stream.read(&mut [0; 512]) {
        Ok(0) => true,
        Ok(_) => is_closed(stream, wait),
        Err(err) => !matches!(
            err.kind(),
            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
        ),
    }
}

#[test]
fn a_slow_first_line_does_not_keep_the_connection() {
    let server = idle_server();
    let stream = TcpStream::connect(server.session().addr).unwrap();
    let mut writer = stream.try_clone().unwrap();
    thread::spawn(move || {
        while writer.write_all(b" ").is_ok() {
            thread::sleep(Duration::from_millis(500));
        }
    });
    let start = Instant::now();
    assert!(
        is_closed(&stream, Duration::from_secs(12)),
        "the server kept the connection"
    );
    assert!(
        start.elapsed() < Duration::from_secs(7),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn clients_without_the_token_cannot_use_up_the_server() {
    let server = idle_server();
    let waiting: Vec<TcpStream> = (0..40)
        .map(|_| TcpStream::connect(server.session().addr).unwrap())
        .collect();
    thread::sleep(Duration::from_millis(300));
    let closed = waiting
        .iter()
        .filter(|stream| is_closed(stream, Duration::from_millis(50)))
        .count();
    assert!(
        closed >= 20,
        "the server kept {} waiting connections",
        40 - closed
    );
}

#[test]
fn a_login_with_a_different_protocol_version_has_no_effect() {
    let app = send_to_server_with(|session| {
        let token = serde_json::to_string(&session.token).unwrap();
        let login = format!(
            r#"{{"jsonrpc":"1.0","id":1,"method":"session.authenticate","params":{{"token":{token}}}}}"#
        );
        format!("{login}\n{SPAWN}\n")
    });
    assert_eq!(app.world.entity_count(), 0);
}

#[test]
fn a_client_connects_only_to_this_computer() {
    let session: RpcSession =
        serde_json::from_str(r#"{"addr":"0.0.0.0:9","token":"test"}"#).unwrap();
    let error = RpcClient::connect(&session)
        .err()
        .expect("the client connected");
    assert!(error.to_string().contains("loopback"), "{error}");
}

#[test]
fn a_long_login_line_has_no_effect() {
    let app = send_to_server_with(|session| {
        let token = serde_json::to_string(&session.token).unwrap();
        let padding = " ".repeat(2000);
        let login = format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"session.authenticate","params":{{"token":{token}}}{padding}}}"#
        );
        format!("{login}\n{SPAWN}\n")
    });
    assert_eq!(app.world.entity_count(), 0);
}

#[test]
fn a_command_with_a_different_protocol_version_closes_the_connection() {
    let app = send_to_server_with(|session| {
        let token = serde_json::to_string(&session.token).unwrap();
        let login = format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"session.authenticate","params":{{"token":{token}}}}}"#
        );
        let old = r#"{"jsonrpc":"1.0","id":2,"method":"scene.spawn","params":{}}"#;
        format!("{login}\n{old}\n{SPAWN}\n")
    });
    assert_eq!(app.world.entity_count(), 0);
}

#[test]
fn a_client_that_must_wait_gets_a_clear_message() {
    let server = idle_server();
    let waiting: Vec<TcpStream> = (0..40)
        .map(|_| TcpStream::connect(server.session().addr).unwrap())
        .collect();
    let mut text = String::new();
    let mut last = &waiting[39];
    last.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
    let _ = last.read_to_string(&mut text);
    assert!(text.contains("busy"), "{text:?}");
}

#[test]
fn a_slow_reply_does_not_keep_a_client_waiting() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let session: RpcSession = serde_json::from_value(serde_json::json!({
        "addr": listener.local_addr().unwrap(),
        "token": "test",
    }))
    .unwrap();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        while stream.write_all(b" ").is_ok() {
            thread::sleep(Duration::from_millis(300));
        }
    });
    let (sender, receiver) = std::sync::mpsc::channel();
    thread::spawn(move || sender.send(RpcClient::connect(&session).is_err()));
    let failed = receiver
        .recv_timeout(Duration::from_secs(6))
        .expect("the client waited for the slow reply");
    assert!(failed);
}

#[test]
fn a_long_login_reply_is_refused() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let session: RpcSession = serde_json::from_value(serde_json::json!({
        "addr": listener.local_addr().unwrap(),
        "token": "test",
    }))
    .unwrap();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let padding = "x".repeat(5000);
        let reply = format!(r#"{{"jsonrpc":"2.0","id":1,"result":{{"padding":"{padding}"}}}}"#);
        let _ = writeln!(stream, "{reply}");
        thread::sleep(Duration::from_secs(1));
    });
    assert!(RpcClient::connect(&session).is_err());
}

#[test]
fn json_that_is_not_a_request_gets_the_invalid_request_code() {
    let (_, replies) = exchange_with_server(|session| {
        let token = serde_json::to_string(&session.token).unwrap();
        let login = format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"session.authenticate","params":{{"token":{token}}}}}"#
        );
        format!("{login}\n{{\"method\":\"x\"}}\n")
    });
    let last = replies.lines().last().unwrap_or_default();
    assert!(last.contains("-32600"), "{replies}");
}

fn login(session: &RpcSession) -> String {
    let token = serde_json::to_string(&session.token).unwrap();
    format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"session.authenticate","params":{{"token":{token}}}}}"#
    )
}

#[test]
fn a_login_with_the_token_key_two_times_has_no_effect() {
    let app = send_to_server_with(|session| {
        let token = serde_json::to_string(&session.token).unwrap();
        let login = format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"session.authenticate","params":{{"token":"incorrect","token":{token}}}}}"#
        );
        format!("{login}\n{SPAWN}\n")
    });
    assert_eq!(app.world.entity_count(), 0);
}

#[test]
fn params_with_a_key_two_times_get_the_invalid_params_code_and_the_path() {
    let (app, replies) = exchange_with_server(|session| {
        let spawn =
            r#"{"jsonrpc":"2.0","id":2,"method":"scene.spawn","params":{"name":"a","name":"b"}}"#;
        format!("{}\n{spawn}\n{SPAWN}\n", login(session))
    });
    let lines: Vec<&str> = replies.lines().collect();
    assert!(
        lines.len() == 3
            && lines[1].contains(r#""id":2"#)
            && lines[1].contains("-32602")
            && lines[1].contains(r#"params.name: the object has the key \"name\" two times"#),
        "{replies}"
    );
    assert_eq!(app.world.entity_count(), 1, "the connection stays open");
}

#[test]
fn a_request_with_a_key_two_times_gets_the_invalid_request_code_and_the_path() {
    let (app, replies) = exchange_with_server(|session| {
        let spawn =
            r#"{"jsonrpc":"2.0","id":2,"method":"scene.spawn","method":"scene.spawn","params":{}}"#;
        format!("{}\n{spawn}\n", login(session))
    });
    assert_eq!(app.world.entity_count(), 0);
    let last = replies.lines().last().unwrap_or_default();
    assert!(
        last.contains("-32600")
            && last.contains(r#"method: the object has the key \"method\" two times"#),
        "{replies}"
    );
}

#[test]
fn a_login_with_a_value_that_the_request_ignores_cannot_hide_a_token_two_times() {
    let app = send_to_server_with(|session| {
        let token = serde_json::to_string(&session.token).unwrap();
        let login = format!(
            r#"{{"z":1e999,"jsonrpc":"2.0","id":1,"method":"session.authenticate","params":{{"token":"incorrect","token":{token}}}}}"#
        );
        format!("{login}\n{SPAWN}\n")
    });
    assert_eq!(app.world.entity_count(), 0);
}

/// The last reply of the server to a line after the login.
fn reply_to(line: &'static str) -> String {
    let (_, replies) = exchange_with_server(|session| format!("{}\n{line}\n", login(session)));
    replies.lines().last().unwrap_or_default().to_owned()
}

#[test]
fn a_syntax_error_in_params_gets_the_parse_error_code() {
    for line in [
        r#"{"jsonrpc":"2.0","id":2,"method":"scene.spawn","params":{"x":tru}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"scene.spawn","params":{"x":1"#,
    ] {
        let reply = reply_to(line);
        assert!(reply.contains("-32700"), "{line}: {reply}");
    }
}

#[test]
fn an_id_two_times_after_params_with_a_key_two_times_gives_the_id_error() {
    let reply = reply_to(
        r#"{"jsonrpc":"2.0","method":"scene.spawn","params":{"a":1,"a":2},"id":2,"id":3}"#,
    );
    assert!(
        reply.contains("-32600") && reply.contains("duplicate field `id`"),
        "{reply}"
    );
}
