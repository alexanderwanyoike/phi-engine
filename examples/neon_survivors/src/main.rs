//! Dogfood Game #1: Neon Survivors (2D TypeScript Arcade Game)
//!
//! All gameplay logic lives in hot-reloading TypeScript under `scripts/`.

use std::path::PathBuf;

use phi_engine::prelude::*;

fn script_entry() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("scripts")
        .join("game.ts")
}

fn build_app(headless_audio: bool) -> App {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin)
        .add_plugin(AudioPlugin {
            headless: headless_audio,
        })
        .add_plugin(ScriptPlugin::new(script_entry()));
    app
}

fn main() {
    let config = GameConfig {
        title: "Phi Engine — Neon Survivors".to_string(),
        ..Default::default()
    };

    run_game(config, build_app, |app, frame| {
        let angle = frame as f32 * 0.06;
        if let Some(input) = app.world.get_resource_mut::<InputState>() {
            input.inject_synthetic(SyntheticInput {
                active: true,
                move_x: angle.cos() * 0.72,
                move_y: angle.sin() * 0.72,
                fire: true,
                dash: frame == 45,
                aim_x: 1.0,
                aim_y: 0.0,
            });
        }
    });
}
