//! The gamepad vibration of Neon Survivors. The app has no window host, so no motor moves.

use std::collections::HashSet;

use phi_core::{App, Color, Entity, Stage, World};
use phi_engine::scene::Particles;
use phi_input::{LoggedPulse, Vibration};
use phi_script::ScriptRuntime;

use crate::{frames, start_after_loads, FRAME};

/// The colour of the hit burst of the player. Only an accepted hit spawns it.
const PLAYER_HIT: Color = Color::rgba(1.0, 0.18, 0.28, 1.0);

/// Each hit burst of the player that was in the world.
#[derive(Default)]
struct PlayerHits(HashSet<Entity>);

fn record_player_hits(world: &mut World) {
    let hits: Vec<Entity> = world
        .query::<Particles>()
        .into_iter()
        .filter(|(_, particles)| particles.tint == PLAYER_HIT)
        .map(|(entity, _)| entity)
        .collect();
    world.resource_or_default::<PlayerHits>().0.extend(hits);
}

fn player_hits(app: &mut App) -> usize {
    app.world.resource_or_default::<PlayerHits>().0.len()
}

fn pulses(app: &App) -> Vec<LoggedPulse> {
    let vibration = app.world.get_resource::<Vibration>().unwrap();
    vibration.log().iter().copied().collect()
}

/// The levels and the time of a pulse, before the strength of the player.
fn shape(pulse: &LoggedPulse) -> (f32, f32, f32) {
    (pulse.low, pulse.high, pulse.seconds)
}

/// Runs the game with no input until an enemy hits the player.
fn play_until_the_first_hit(app: &mut App) {
    app.add_system(Stage::Update, record_player_hits);
    for _ in 0..frames(60.0) {
        app.step_frames(1, FRAME);
        if player_hits(app) > 0 {
            let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
            assert_eq!(runtime.first_error(), None);
            return;
        }
    }
    panic!("no enemy hit the player in 60 s of game time");
}

#[test]
fn one_accepted_hit_gives_one_pulse() {
    let mut app = start_after_loads();

    play_until_the_first_hit(&mut app);

    let pulses = pulses(&app);
    let shapes: Vec<_> = pulses.iter().map(shape).collect();
    assert_eq!(shapes, [(0.5, 0.5, 0.15)], "{pulses:?}");
}
