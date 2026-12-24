//! The `phi rpc` program gives the answers of the RPC cases from a game that runs.

#[path = "../../phi_rpc/tests/physics_tools/game.rs"]
mod game;

use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use phi_core::App;
use phi_rpc::{GameLock, RpcDispatcher, RpcTcpServer};
use serde_json::{json, Value};

/// A game with no window that `phi rpc` finds through the lock and the session of its folder.
struct Game {
    app: App,
    server: RpcTcpServer,
    folder: PathBuf,
    _lock: GameLock,
}

impl Game {
    fn new(dimension: &Value) -> Self {
        let mut app = game::game();
        let mut rpc = RpcDispatcher::new(64, 64, game::project());
        let scene = json!({ "path": game::scene(dimension) });
        rpc.dispatch(&mut app, "scene.load", scene).unwrap();
        let folder = std::env::temp_dir().join(format!(
            "phi-cli-physics-{}-{:?}-{}",
            std::process::id(),
            std::thread::current().id(),
            dimension.as_str().unwrap()
        ));
        std::fs::create_dir_all(&folder).unwrap();
        let lock = GameLock::acquire(&folder).unwrap();
        let server = RpcTcpServer::start(rpc).unwrap();
        server.session().save(&folder).unwrap();
        Self {
            app,
            server,
            folder,
            _lock: lock,
        }
    }

    fn run(&mut self, words: &Value) -> Output {
        let words = words.as_array().unwrap().iter();
        let mut phi: Child = Command::new(env!("CARGO_BIN_EXE_phi"))
            .args(["rpc", "--project"])
            .arg(&self.folder)
            .args(words.map(|word| word.as_str().unwrap()))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let end = Instant::now() + Duration::from_secs(30);
        while phi.try_wait().unwrap().is_none() {
            assert!(Instant::now() < end, "phi rpc did not end");
            self.server.poll(&mut self.app);
            std::thread::sleep(Duration::from_millis(1));
        }
        phi.wait_with_output().unwrap()
    }
}

impl Drop for Game {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

#[test]
fn the_physics_commands_give_the_answers_of_the_rpc_cases() {
    for dimension in ["2d", "3d"] {
        let mut game = Game::new(&json!(dimension));
        for case in game::cases() {
            if case["params"]["dimension"] != dimension {
                continue;
            }
            let output = game.run(&case["cli"]);
            let answer = serde_json::from_slice(&output.stdout)
                .unwrap_or_else(|_| panic!("{}: {output:?}", case["cli"]));
            game::assert_same(&answer, &case["answer"], &case["cli"]);
        }
    }
}

#[test]
fn a_wrong_count_of_numbers_shows_the_error_of_the_game() {
    let mut game = Game::new(&json!("2d"));
    let words = [
        "overlap",
        "2d",
        "--shape",
        "{\"circle\":{}}",
        "--position",
        "0,1,2",
    ];
    let output = game.run(&json!(words));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        stderr
            .contains("physics.overlap with dimension 2d needs position with 2 numbers. It got 3."),
        "{stderr}"
    );
}
