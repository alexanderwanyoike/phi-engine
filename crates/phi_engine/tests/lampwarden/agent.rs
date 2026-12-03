//! An agent plays Lampwarden with the playtest methods of RPC, which `phi_mcp` also uses.

use phi_engine::prelude::{ProjectFolder, RpcDispatcher};
use phi_engine::ui::UiFocus;
use serde_json::{json, Value};

use crate::game::{frames, Game, FRAME, SCENE_CHANGE};
use crate::project::project_dir;

/// Sends the playtest methods of RPC to the game.
struct Agent {
    rpc: RpcDispatcher,
}

impl Agent {
    fn new() -> Self {
        Self {
            rpc: RpcDispatcher::new(64, 64, ProjectFolder::new(project_dir())),
        }
    }

    fn call(&mut self, game: &mut Game, method: &str, params: Value) {
        if let Err(err) = self.rpc.dispatch(&mut game.app, method, params) {
            panic!("{method} failed: {err}");
        }
    }

    fn step(&mut self, game: &mut Game, seconds: f32) {
        let count = frames(seconds);
        self.call(
            game,
            "playtest.step",
            json!({ "count": count, "dt": FRAME }),
        );
        game.assert_no_script_error();
    }

    /// Holds the action for one frame, and then releases it for one frame.
    fn tap(&mut self, game: &mut Game, action: &str) {
        self.call(
            game,
            "playtest.input",
            json!({ "actions": { action: true } }),
        );
        self.step(game, FRAME);
        self.call(
            game,
            "playtest.input",
            json!({ "actions": { action: false } }),
        );
        self.step(game, FRAME);
    }
}

#[test]
fn an_agent_presses_start_on_the_title_with_the_rpc_playtest_input() {
    let mut game = Game::from_title();
    let start = game.button("Start").expect("the title has a Start button");
    let mut agent = Agent::new();

    // The title menu is modal, so it gives the focus to its first button.
    agent.step(&mut game, FRAME);
    let focus = game.app.world.get_resource::<UiFocus>().unwrap();
    assert_eq!(focus.focused(), Some(start));
    agent.tap(&mut game, "ui_accept");
    agent.step(&mut game, SCENE_CHANGE);

    assert!(game.is_playing_night(1), "{}", game.screen());
}
