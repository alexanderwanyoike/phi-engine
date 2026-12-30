//! The 2D solver gives one exact recording, which Chromium must give too.

#[path = "support/fixture_replay.rs"]
mod fixture_replay;

use fixture_replay::FixtureReplay;
use phi_core::{App, Entity, Name, Transform2D};
use phi_engine::GameState;
use phi_physics::PhysicsWorld2D;

const STEPS: usize = 300;
/// `LateKick` pushes the sleeper in this fixed step.
const KICK: usize = 200;

struct Run {
    replay: FixtureReplay,
    states: Vec<GameState>,
    /// Whether the sleeper sleeps after each step.
    sleeper_asleep: Vec<bool>,
}

impl Run {
    fn play() -> Self {
        let mut replay = FixtureReplay::load("physics_2d_replay");
        let sleeper = entity(&replay.app, "Sleeper");
        let mut states = Vec::new();
        let mut sleeper_asleep = Vec::new();
        for _ in 0..STEPS {
            states.push(replay.step());
            sleeper_asleep.push(is_sleeping(&replay.app, sleeper));
        }
        replay.assert_no_script_error();
        Self {
            replay,
            states,
            sleeper_asleep,
        }
    }

    /// The world position of `name` after `step` fixed steps.
    fn at(&self, step: usize, name: &str) -> [f32; 2] {
        self.states[step - 1].positions2d[name]
    }

    fn transform(&self, name: &str) -> Transform2D {
        let app = &self.replay.app;
        *app.world
            .get_component::<Transform2D>(entity(app, name))
            .unwrap()
    }
}

fn entity(app: &App, name: &str) -> Entity {
    app.world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .unwrap()
        .0
}

fn is_sleeping(app: &App, body: Entity) -> bool {
    let physics = app.world.get_resource::<PhysicsWorld2D>().unwrap();
    physics.body(body).unwrap().is_sleeping()
}

#[test]
fn the_bodies_sleep_at_the_heights_of_their_contacts() {
    let run = Run::play();
    for (name, height) in [
        ("Box", 0.4),
        ("Pill", 0.3),
        ("Wedge", 0.5),
        ("Compound", 0.4),
    ] {
        let [x, y] = run.at(STEPS, name);
        assert!((y - height).abs() < 1e-3, "{name} rests at {x}, {y}");
    }
    assert!(
        run.at(STEPS, "Ball")[0] < -8.0,
        "the ball rolls down the slope"
    );
    for name in ["Box", "Ball", "Pill", "Wedge", "Compound"] {
        let body = entity(&run.replay.app, name);
        assert!(is_sleeping(&run.replay.app, body), "{name} does not sleep");
    }
}

/// Without its mirror, the wedge lands with its long side on the ledge and stays tilted.
#[test]
fn the_mirrored_wedge_turns_back_and_rests_flat_beside_the_ledge() {
    let run = Run::play();
    let rotation = run.transform("Wedge").rotation;
    assert!(rotation.abs() < 1e-3, "the wedge rests at {rotation} rad");
}

#[test]
fn the_compound_body_keeps_the_local_places_of_its_child_colliders() {
    let run = Run::play();
    for (name, expected) in [("Left", [-0.6, 0.0]), ("Right", [0.6, 0.0])] {
        assert_eq!(run.transform(name).position.to_array(), expected);
    }
}

#[test]
fn the_rider_stays_on_the_platform_and_moves_with_it() {
    let run = Run::play();
    for step in 1..=STEPS {
        let [rider_x, rider_y] = run.at(step, "Rider");
        let platform_x = run.at(step, "Platform")[0];
        assert!(
            (rider_y - 1.6).abs() < 0.01 && (rider_x - platform_x).abs() < 1.5,
            "the rider is at {rider_x}, {rider_y} and the platform at {platform_x} in step {step}"
        );
    }
    // The platform starts at full speed, so the rider slips for about 28 steps first.
    let platform = run.at(75, "Platform")[0] - run.at(30, "Platform")[0];
    let rider = run.at(75, "Rider")[0] - run.at(30, "Rider")[0];
    assert!(
        (rider - platform).abs() < 1e-4,
        "the rider moves {rider}, the platform {platform}"
    );
}

#[test]
fn the_sleeper_sleeps_with_the_same_bits_until_the_kick_and_then_wakes_and_moves() {
    let run = Run::play();
    assert!(
        run.sleeper_asleep[KICK - 2],
        "the sleeper is awake before the kick"
    );
    assert!(
        !run.sleeper_asleep[KICK - 1],
        "the kick does not wake the sleeper"
    );
    let asleep = run.at(KICK - 40, "Sleeper").map(f32::to_bits);
    for step in KICK - 40..KICK {
        let bits = run.at(step, "Sleeper").map(f32::to_bits);
        assert_eq!(bits, asleep, "the sleeper moves in step {step}");
    }
    let [x, y] = run.at(KICK + 5, "Sleeper");
    let [start_x, start_y] = run.at(KICK - 1, "Sleeper");
    assert!(
        x > start_x && y > start_y,
        "the kick moves the sleeper to {x}, {y}"
    );
}

#[test]
fn the_walker_climbs_the_step_to_its_left_and_walks_down_from_it() {
    let run = Run::play();
    let top = (1..=STEPS)
        .map(|step| run.at(step, "Walker")[1])
        .fold(f32::MIN, f32::max);
    // The capsule stands 0.61 above a surface, and the step is 0.2 high.
    assert!(
        (top - 0.81).abs() < 0.02,
        "the walker is at most {top} high"
    );
    let [x, y] = run.at(STEPS, "Walker");
    assert!(
        x < -18.3 && (y - 0.61).abs() < 0.02,
        "the walker ends at {x}, {y}"
    );
}

/// The box has its centre at (16, 8), and the centre of the floater stays 1.24 from it.
#[test]
fn the_floater_slides_into_each_corner_of_its_box() {
    let run = Run::play();
    let corner = 1.5 - 0.25 - 0.01;
    for step in 1..=STEPS {
        let [x, y] = run.at(step, "Floater");
        assert!(
            (x - 16.0).abs() <= corner + 1e-3 && (y - 8.0).abs() <= corner + 1e-3,
            "the floater leaves its box at {x}, {y} in step {step}"
        );
    }
    for (step, [cx, cy]) in [
        (60, [1.0, 1.0]),
        (120, [-1.0, 1.0]),
        (180, [-1.0, -1.0]),
        (240, [1.0, -1.0]),
    ] {
        let [x, y] = run.at(step, "Floater");
        let expected = [16.0 + cx * corner, 8.0 + cy * corner];
        assert!(
            (x - expected[0]).abs() < 0.01 && (y - expected[1]).abs() < 0.01,
            "the floater is at {x}, {y} in step {step}, not at {expected:?}"
        );
    }
}

#[test]
fn the_2d_replay_gives_its_recording_exactly() {
    let run = Run::play();
    run.replay.assert_recording(&run.states);
}
