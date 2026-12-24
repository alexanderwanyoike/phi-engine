//! The gamepad vibration of Neon Survivors. The app has no window host, so no motor moves.

use std::collections::HashSet;

use phi_core::{App, Color, Entity, Name, Stage, Time, Transform2D, World};
use phi_engine::asset::step_frames_after_held_loads;
use phi_engine::scene::Particles;
use phi_input::{InputState, LoggedPulse, Vibration};
use phi_script::ScriptRuntime;

use crate::{build, frames, run_for, set_player, start_after_loads, FRAME, ONE_HIT};

/// The time of immunity after an accepted hit.
const IMMUNITY: f32 = 1.0;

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

fn assert_no_script_error(app: &App) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
}

/// Runs the game with no input until an enemy hits the player.
fn play_until_the_first_hit(app: &mut App) {
    app.add_system(Stage::Update, record_player_hits);
    for _ in 0..frames(60.0) {
        app.step_frames(1, FRAME);
        if player_hits(app) > 0 {
            assert_no_script_error(app);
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

/// Puts an enemy on the player before the scripts run, so that an enemy touches the player in
/// each fixed step.
fn hold_an_enemy_on_the_player(world: &mut World) {
    let names = world.query::<Name>();
    let find = |wanted: &[&str]| {
        names
            .iter()
            .find(|(_, name)| wanted.contains(&name.0.as_str()))
            .map(|&(entity, _)| entity)
    };
    let (Some(player), Some(enemy)) = (find(&["Player"]), find(&["NeonSwarmer", "NeonTank"]))
    else {
        return;
    };
    let position = world.get_component::<Transform2D>(player).unwrap().position;
    world
        .get_component_mut::<Transform2D>(enemy)
        .unwrap()
        .position = position;
}

/// The game with an enemy on the player, until the first accepted hit.
fn start_with_an_enemy_on_the_player() -> App {
    let mut app = start_after_loads();
    app.add_system(Stage::PreUpdate, hold_an_enemy_on_the_player);
    play_until_the_first_hit(&mut app);
    app
}

fn press_dash(app: &mut App, pressed: bool) {
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_synthetic_action("dash", pressed);
}

/// The seconds between two pulses.
fn seconds_between(app: &App, first: &LoggedPulse, next: &LoggedPulse) -> f32 {
    let fixed_dt = app.world.get_resource::<Time>().unwrap().fixed_dt;
    (next.step - first.step) as f32 * fixed_dt
}

#[test]
fn the_time_of_immunity_gives_no_pulse() {
    let mut app = start_with_an_enemy_on_the_player();

    run_for(&mut app, 3.5);

    assert_no_script_error(&app);
    let pulses = pulses(&app);
    assert_eq!(
        pulses.len(),
        player_hits(&mut app),
        "a pulse with no accepted hit"
    );
    assert!(
        pulses.len() >= 3,
        "the enemy did not touch the player: {pulses:?}"
    );
    for pair in pulses.windows(2) {
        let seconds = seconds_between(&app, &pair[0], &pair[1]);
        assert!(
            seconds >= IMMUNITY - 1e-3,
            "two pulses {seconds} s apart: {pair:?}"
        );
    }
}

#[test]
fn a_dash_at_the_end_of_the_immunity_gives_no_pulse() {
    let mut app = start_with_an_enemy_on_the_player();
    // The dash starts before the immunity ends, and the enemy still touches the player.
    run_for(&mut app, IMMUNITY - 0.05);
    press_dash(&mut app, true);
    app.step_frames(1, FRAME);
    press_dash(&mut app, false);

    run_for(&mut app, IMMUNITY);

    assert_no_script_error(&app);
    let pulses = pulses(&app);
    assert_eq!(
        pulses.len(),
        player_hits(&mut app),
        "a pulse with no accepted hit"
    );
    let [first, next, ..] = pulses.as_slice() else {
        panic!("no hit after the dash: {pulses:?}");
    };
    let seconds = seconds_between(&app, first, next);
    assert!(
        seconds > IMMUNITY + 0.1,
        "a hit {seconds} s after the first, during the dash"
    );
}

#[test]
fn the_hit_that_empties_the_shield_gives_a_stronger_pulse() {
    let mut app = build();
    set_player(&mut app, ONE_HIT);
    app.startup();
    step_frames_after_held_loads(&mut app, 2, FRAME).unwrap();

    play_until_the_first_hit(&mut app);

    let shapes: Vec<_> = pulses(&app).iter().map(shape).collect();
    assert_eq!(shapes, [(1.0, 0.6, 0.45)]);
}
