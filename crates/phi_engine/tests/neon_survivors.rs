//! Plays Neon Survivors without a window and checks its hit effects.

use std::collections::HashSet;
use std::path::Path;

use phi_core::{App, Entity};
use phi_engine::asset::AssetServer;
use phi_engine::scene::Particles;
use phi_engine::LoadedProject;
use phi_input::InputState;
use phi_script::ScriptRuntime;

const HIT_BURST: &str = "assets/effects/hit-burst.vfx";

const FRAME: f32 = 1.0 / 60.0;

fn start() -> App {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/neon_survivors");
    let mut app = LoadedProject::load(dir)
        .expect("the project loads")
        .build_app(true)
        .expect("the scene loads");
    app.startup();
    app
}

/// The entities that play the hit burst effect.
fn hit_bursts(app: &App) -> HashSet<Entity> {
    let server = app.world.get_resource::<AssetServer>().unwrap();
    app.world
        .query::<Particles>()
        .into_iter()
        .filter(|(_, particles)| {
            server
                .path(particles.effect)
                .is_some_and(|path| path.to_string() == HIT_BURST)
        })
        .map(|(entity, _)| entity)
        .collect()
}

#[test]
fn neon_hit_spawns_hit_burst_effect() {
    let mut app = start();
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_synthetic_action("shoot", true);

    let mut seen = HashSet::new();
    for _ in 0..(12.0 / FRAME) as u32 {
        app.step_frames(1, FRAME);
        seen.extend(hit_bursts(&app));
        if !seen.is_empty() {
            break;
        }
    }
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    assert!(!seen.is_empty(), "no hit spawned the hit burst effect");

    app.step_frames((1.0 / FRAME) as u32, FRAME);
    let left: Vec<_> = seen
        .iter()
        .filter(|&&entity| app.world.is_alive(entity))
        .collect();
    assert!(
        left.is_empty(),
        "the burst entities stay after the effect: {left:?}"
    );
}
