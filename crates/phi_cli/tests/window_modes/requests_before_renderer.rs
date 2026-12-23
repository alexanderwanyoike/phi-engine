//! A request that comes while the game has no renderer waits for it. No other request comes after
//! it that can wake the game.

use std::path::Path;
use std::sync::mpsc::channel;
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

use phi_rpc::{RpcClient, RpcSession};
use serde_json::{json, Value};

use super::fixture_copy::fresh_copy;
use super::running::{Running, TIME_LIMIT};
use super::virtual_screen::VirtualScreen;

/// A connection from the time that the game has its server, which is before its window opens.
fn start_and_connect(screen: &VirtualScreen, test: &str, level: &str) -> (Running, RpcClient) {
    let project = fresh_copy("screenshot_ok", test);
    let game = screen.start_game(&project, &["--rpc", "--render-level", level], &[]);
    let session = first_session(&project);
    let client = RpcClient::connect(&session).expect("a connection to the game");
    (game, client)
}

fn first_session(project: &Path) -> RpcSession {
    let start = Instant::now();
    loop {
        if let Ok(session) = RpcSession::load(project) {
            return session;
        }
        assert!(start.elapsed() < TIME_LIMIT, "the game has no server");
        sleep(Duration::from_millis(1));
    }
}

/// A client waits for an answer with no end, so a thread asks.
fn ask(mut client: RpcClient, params: Value) -> (RpcClient, Value) {
    let (sender, answers) = channel();
    spawn(move || {
        let answer = client.call("render.level", params);
        // The test can end before the answer comes.
        let _ = sender.send((client, answer));
    });
    let answer = answers.recv_timeout(TIME_LIMIT);
    let (client, answer) = answer.expect("an answer before the time limit");
    (client, answer.expect("the render level"))
}

#[test]
#[ignore = "needs Xvfb and an OpenGL driver"]
fn a_request_before_the_first_renderer_gets_its_answer() {
    let test = "modes_request_at_start";
    let screen = VirtualScreen::start(test, "640x480x24");
    let (_game, client) = start_and_connect(&screen, test, "auto");

    let (_, answer) = ask(client, json!({}));

    assert_eq!(answer["requested"], "auto");
}

#[test]
#[ignore = "needs Xvfb and an OpenGL driver"]
fn a_request_during_a_change_of_the_render_level_gets_its_answer() {
    let test = "modes_request_at_level_change";
    let screen = VirtualScreen::start(test, "640x480x24");
    let (_game, client) = start_and_connect(&screen, test, "basic");
    let (mut client, mut answer) = ask(client, json!({ "level": "auto" }));
    assert_eq!(answer["level"], "basic");

    // The first request can come before the game takes its old renderer away.
    let start = Instant::now();
    while answer["level"] == "basic" {
        assert!(start.elapsed() < TIME_LIMIT, "the level did not change");
        (client, answer) = ask(client, json!({}));
    }
}
