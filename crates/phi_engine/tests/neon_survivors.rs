//! Plays Neon Survivors without a window and checks its hit effects.

use std::collections::HashSet;
use std::path::Path;

use phi_core::{App, Color, Entity};
use phi_engine::asset::AssetServer;
use phi_engine::scene::{Particles, ParticlesState};
use phi_engine::LoadedProject;
use phi_input::InputState;
use phi_script::ScriptRuntime;

const HIT_BURST: &str = "assets/effects/hit-burst.vfx";

const FRAME: f32 = 1.0 / 60.0;

/// The colour of each hit and its shard count, as the scripts spawn them.
const HITS: [(Color, u32); 5] = [
    (Color::rgba(0.22, 1.0, 0.32, 1.0), 10),
    (Color::rgba(1.0, 0.18, 0.28, 1.0), 8),
    (Color::rgba(0.06, 0.94, 1.0, 1.0), 6),
    (Color::rgba(1.0, 0.38, 0.06, 1.0), 8),
    (Color::rgba(1.0, 0.1, 0.66, 1.0), 5),
];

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

    // The first burst waits for the effect file to load.
    let first = *seen.iter().next().unwrap();
    for _ in 0..30 {
        app.step_frames(1, FRAME);
        if app.world.get_component::<ParticlesState>(first).is_some() {
            break;
        }
    }
    assert_burst_matches_its_hit(&app, first);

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

/// The tint is a hit colour, and the shards of that hit are half diamonds and half circles.
fn assert_burst_matches_its_hit(app: &App, entity: Entity) {
    let tint = app.world.get_component::<Particles>(entity).unwrap().tint;
    let shards = HITS
        .iter()
        .find(|(color, _)| {
            color
                .to_array()
                .iter()
                .zip(tint.to_array())
                .all(|(a, b)| (a - b).abs() < 1e-3)
        })
        .map(|&(_, shards)| shards)
        .unwrap_or_else(|| panic!("the burst tint {tint:?} is not a hit colour"));

    let state = app
        .world
        .get_component::<ParticlesState>(entity)
        .expect("the effect file loads");
    let counts: Vec<(&str, u32)> = state
        .emitters
        .iter()
        .map(|emitter| (emitter.name.as_str(), emitter.count))
        .collect();
    assert_eq!(
        counts,
        [
            ("ring", 1),
            ("diamonds", shards.div_ceil(2)),
            ("circles", shards / 2)
        ]
    );
}
