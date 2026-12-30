//! The warden and the Glooms push the barrels of the courtyard.

use std::f32::consts::FRAC_PI_2;

use phi_audio::{AudioMixer, SoundId};
use phi_core::{Quat, Stage, Transform3D, Vec2, Vec3, World};

use crate::audio::sounds;
use crate::game::{frames, Game, FRAME, LAMPS};
use crate::project::set_property;

/// The barrel has this radius, and the warden and a Gloom have a radius of 0.45 m.
const BARREL_RADIUS: f32 = 0.375;
const HALF_HEIGHT: f32 = 0.5;
/// A line along the south side of the courtyard with no obstacle between x = -9 and x = 9.
const OPEN_Z: f32 = 8.0;

/// Starts with a lantern that uses no oil, so the night does not end.
fn start(glooms: usize) -> Game {
    Game::start_with(|app| {
        set_property(app, "Night", "glooms", glooms.into());
        set_property(app, "Lantern", "oilPerSecond", 0.into());
    })
}

/// The barrel sounds that played.
#[derive(Default)]
struct Knocks {
    volumes: Vec<f32>,
    /// A sound stays in the mixer for its length, so more than one frame sees it.
    seen: Vec<SoundId>,
}

/// Runs in `Update`, after the scripts.
fn record_knocks(world: &mut World) {
    for sound in sounds(world) {
        let mixer = world.get_resource::<AudioMixer>().unwrap();
        let volume = mixer.sound_volume(sound.id).unwrap();
        let knocks = world.resource_or_default::<Knocks>();
        if sound.path == "assets/sounds/hit.wav" && !knocks.seen.contains(&sound.id) {
            knocks.seen.push(sound.id);
            knocks.volumes.push(volume);
        }
    }
}

/// Starts with no Glooms, so each `hit.wav` is the sound of a barrel.
fn start_with_knocks() -> Game {
    let mut game = start(0);
    game.app.add_system(Stage::Update, record_knocks);
    game
}

/// The volumes of the barrel sounds since the last call.
fn take_knocks(game: &mut Game) -> Vec<f32> {
    std::mem::take(&mut game.app.world.resource_or_default::<Knocks>().volumes)
}

/// Puts the entity at this place on the ground and keeps its height.
fn put(game: &mut Game, name: &str, x: f32, z: f32) {
    let entity = game.entity(name);
    let place = &mut game
        .app
        .world
        .get_component_mut::<Transform3D>(entity)
        .unwrap()
        .position;
    (place.x, place.z) = (x, z);
}

/// Lifts the entity this far above its place.
fn lift(game: &mut Game, name: &str, height: f32) {
    let entity = game.entity(name);
    let transform = game.app.world.get_component_mut::<Transform3D>(entity);
    transform.unwrap().position.y += height;
}

fn ground(position: Vec3) -> Vec2 {
    Vec2::new(position.x, position.z)
}

#[test]
fn the_warden_pushes_a_barrel_and_the_barrel_stops_again() {
    let mut game = start(0);
    put(&mut game, "Barrel1", -5.0, OPEN_Z);
    put(&mut game, "Warden", -7.0, OPEN_Z);
    game.run(FRAME);

    game.walk(1.0, 0.0);
    game.run(2.0);
    let pushed = game.position("Barrel1");
    assert!(
        pushed.x > -5.0 + 2.0,
        "the warden did not push the barrel: {pushed}"
    );
    let gap = ground(pushed).distance(ground(game.position("Warden")));
    assert!(gap > 0.8, "the warden is in the barrel, {gap} m from it");

    game.walk(0.0, 0.0);
    game.run(3.0);
    let stopped = game.position("Barrel1");
    game.run(1.0);
    assert_eq!(game.position("Barrel1"), stopped, "the barrel still moves");
    assert!(
        (stopped.y - HALF_HEIGHT).abs() < 0.03,
        "the barrel does not stand on the ground: {stopped}"
    );
}

/// Starts a night with one Gloom, which appears at the first gate at (-13, 0).
fn start_with_one_gloom() -> Game {
    start(1)
}

/// The number of frames until the Gloom is this close to the point.
fn frames_until_the_gloom_is_near(game: &mut Game, goal: Vec2, distance: f32) -> Option<u32> {
    (0..frames(60.0)).find(|_| {
        game.run(FRAME);
        ground(game.position("Gloom1")).distance(goal) <= distance
    })
}

#[test]
fn a_gloom_pushes_its_way_between_two_barrels_that_are_too_close_for_it() {
    let mut game = start_with_one_gloom();
    put(&mut game, "Gloom1", -6.0, OPEN_Z);
    // The gap between the barrels is 0.45 m, and a Gloom is 0.9 m wide.
    put(&mut game, "Barrel1", -4.0, OPEN_Z - 0.6);
    put(&mut game, "Barrel2", -4.0, OPEN_Z + 0.6);
    put(&mut game, "Warden", 0.0, OPEN_Z);

    let goal = Vec2::new(0.0, OPEN_Z);
    let reached = frames_until_the_gloom_is_near(&mut game, goal, 1.0);
    // The way of 5 m takes 2.3 s at the speed of the first night with nothing in the way.
    assert!(
        reached.is_some_and(|count| count < frames(8.0)),
        "the Gloom reached the warden after {reached:?} frames"
    );
}

#[test]
fn a_gloom_gets_past_one_barrel_in_its_way() {
    let mut game = start_with_one_gloom();
    put(&mut game, "Gloom1", -6.0, OPEN_Z);
    put(&mut game, "Barrel1", -4.5, OPEN_Z);
    put(&mut game, "Warden", 0.0, OPEN_Z);

    let goal = Vec2::new(0.0, OPEN_Z);
    let reached = frames_until_the_gloom_is_near(&mut game, goal, 1.0);
    // The Gloom pushes the barrel to the warden, and then goes around it.
    assert!(
        reached.is_some_and(|count| count < frames(8.0)),
        "the Gloom reached the warden after {reached:?} frames"
    );
}

#[test]
fn a_gloom_reaches_the_warden_when_it_pins_a_barrel_against_the_base_of_a_lamp() {
    let mut game = start_with_one_gloom();
    let lamp = game.position("Lamp2");
    put(&mut game, "Gloom1", lamp.x - 3.0, lamp.z);
    put(
        &mut game,
        "Barrel1",
        lamp.x - 0.4 - BARREL_RADIUS - 0.02,
        lamp.z,
    );
    put(&mut game, "Warden", lamp.x + 1.5, lamp.z);

    let goal = Vec2::new(lamp.x + 1.5, lamp.z);
    let reached = frames_until_the_gloom_is_near(&mut game, goal, 1.0);
    assert!(
        reached.is_some_and(|count| count < frames(8.0)),
        "the Gloom reached the warden after {reached:?} frames"
    );
}

#[test]
fn a_gloom_that_appears_on_a_barrel_gets_out_and_goes_to_the_warden() {
    let mut game = start_with_one_gloom();
    let gate = game.position("Gloom1");
    put(&mut game, "Barrel1", gate.x, gate.z);
    put(&mut game, "Warden", -8.0, 4.0);

    let goal = Vec2::new(-8.0, 4.0);
    let reached = frames_until_the_gloom_is_near(&mut game, goal, 1.0);
    assert!(
        reached.is_some_and(|count| count < frames(8.0)),
        "the Gloom reached the warden after {reached:?} frames"
    );
}

#[test]
fn the_warden_lights_a_lamp_over_a_barrel_that_it_pins_against_the_lamp() {
    let mut game = start(0);
    for lamp in LAMPS {
        let base = game.position(lamp);
        // The warden comes from the centre of the courtyard, as from the hearth.
        let toward = ground(base).normalize();
        let barrel = ground(base) - toward * (0.4 + BARREL_RADIUS + 0.02);
        let warden = ground(base) - toward * 2.5;
        put(&mut game, "Barrel1", barrel.x, barrel.y);
        put(&mut game, "Warden", warden.x, warden.y);

        game.walk(toward.x, toward.y);
        game.run(0.5);
        game.walk(0.0, 0.0);
        game.hold("light", true);
        game.run(1.5);
        game.hold("light", false);
        let distance = ground(base).distance(ground(game.position("Warden")));
        assert!(
            game.brightness(lamp) > 0.0,
            "{lamp} does not burn, and the warden is {distance} m from it"
        );
    }
}

#[test]
fn the_warden_gets_out_of_each_corner_that_barrels_close() {
    for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let mut game = start(0);
        // The crates in two of the corners leave no more place than this.
        let corner = Vec2::new(12.0 * x, 8.0 * z);
        put(&mut game, "Warden", corner.x, corner.y);
        put(&mut game, "Barrel1", corner.x - 0.9 * x, corner.y);
        put(
            &mut game,
            "Barrel2",
            corner.x - 0.65 * x,
            corner.y - 0.65 * z,
        );
        put(&mut game, "Barrel3", corner.x, corner.y - 0.9 * z);
        put(&mut game, "Barrel4", corner.x - 1.7 * x, corner.y - 0.3 * z);
        game.run(FRAME);

        game.walk_to_point(Vec3::new(8.5 * x, 0.0, 4.0 * z), 0.5);
    }
}

#[test]
fn a_sprint_does_not_push_a_barrel_over_a_wall() {
    let mut game = start(0);
    set_property(&mut game.app, "Lantern", "capacity", 100_000.into());
    for (direction, place) in [
        (Vec2::Y, Vec2::new(-5.0, 6.0)),
        (Vec2::NEG_Y, Vec2::new(-5.0, -5.0)),
        (Vec2::X, Vec2::new(10.0, 0.0)),
        (Vec2::NEG_X, Vec2::new(-10.0, 0.0)),
    ] {
        let barrel = place + direction * 1.0;
        put(&mut game, "Warden", place.x, place.y);
        put(&mut game, "Barrel1", barrel.x, barrel.y);
        game.hold("sprint", true);
        game.walk(direction.x, direction.y);
        game.run(3.0);
        let barrel = game.position("Barrel1");
        assert!(
            barrel.x.abs() < 14.0 && barrel.z.abs() < 10.0 && barrel.y > 0.3,
            "the barrel left the courtyard along {direction}: {barrel}"
        );
    }
}

#[test]
fn a_barrel_knocks_one_time_at_a_wall_also_while_the_warden_still_pushes_it() {
    let mut game = start_with_knocks();
    put(&mut game, "Barrel1", -5.0, 7.0);
    put(&mut game, "Warden", -5.0, 6.0);

    game.walk(0.0, 1.0);
    game.run(3.0);
    assert_eq!(take_knocks(&mut game).len(), 1);
}

#[test]
fn a_barrel_knocks_one_time_when_it_falls_to_the_ground_and_a_harder_fall_is_louder() {
    let mut game = start_with_knocks();
    // A barrel is silent for a short time at the start of a night.
    game.run(0.5);
    let mut fall = |height: f32| {
        lift(&mut game, "Barrel1", height);
        game.run(3.0);
        match take_knocks(&mut game).as_slice() {
            [volume] => *volume,
            knocks => panic!("a fall of {height} m gives {knocks:?}"),
        }
    };
    let (low, high) = (fall(0.2), fall(1.0));
    assert!(low < high, "{low} is not less than {high}");
}

#[test]
fn a_barrel_knocks_one_time_when_it_hits_another_barrel() {
    let mut game = start_with_knocks();
    put(&mut game, "Warden", -7.0, OPEN_Z);
    put(&mut game, "Barrel1", -6.0, OPEN_Z);
    put(&mut game, "Barrel2", -4.0, OPEN_Z);

    game.walk(1.0, 0.0);
    game.run(0.7);
    game.walk(0.0, 0.0);
    game.run(2.0);
    assert!(
        game.position("Barrel2").x > -3.99,
        "the barrels did not meet"
    );
    assert_eq!(take_knocks(&mut game).len(), 1);
}

#[test]
fn a_barrel_knocks_one_time_when_it_hits_two_barrels_together() {
    // The engine gives the event to both barrels of a hit, in the order of their ids. So each
    // barrel must be the one that moves.
    for [moving, left, right] in [
        ["Barrel1", "Barrel2", "Barrel3"],
        ["Barrel2", "Barrel1", "Barrel3"],
        ["Barrel3", "Barrel1", "Barrel2"],
    ] {
        let mut game = start_with_knocks();
        put(&mut game, "Warden", -7.0, OPEN_Z);
        put(&mut game, moving, -6.0, OPEN_Z);
        put(&mut game, left, -4.0, OPEN_Z - 0.4);
        put(&mut game, right, -4.0, OPEN_Z + 0.4);

        game.walk(1.0, 0.0);
        game.run(0.7);
        game.walk(0.0, 0.0);
        game.run(2.0);
        for name in [left, right] {
            assert!(game.position(name).x > -3.99, "{moving} did not hit {name}");
        }
        let knocks = take_knocks(&mut game);
        assert_eq!(knocks.len(), 1, "{moving} hit two barrels");
    }
}

#[test]
fn a_barrel_at_rest_and_a_push_in_the_open_are_silent() {
    let mut game = start_with_knocks();
    game.run(5.0);
    put(&mut game, "Warden", -7.0, OPEN_Z);
    put(&mut game, "Barrel1", -6.0, OPEN_Z);
    game.walk(1.0, 0.0);
    game.run(1.0);
    game.walk(0.0, 0.0);
    game.run(5.0);
    assert!(game.position("Barrel1").x > -5.0, "the barrel did not move");
    assert_eq!(take_knocks(&mut game), Vec::<f32>::new());
}

/// Lays the barrel on its side, so that it rolls along x.
fn lay(game: &mut Game, name: &str, x: f32, z: f32) {
    let entity = game.entity(name);
    let transform = game.app.world.get_component_mut::<Transform3D>(entity);
    let transform = transform.unwrap();
    transform.position = Vec3::new(x, BARREL_RADIUS, z);
    transform.rotation = Quat::from_rotation_x(FRAC_PI_2);
}

fn transform(game: &Game, name: &str) -> Transform3D {
    let entity = game.entity(name);
    *game.app.world.get_component::<Transform3D>(entity).unwrap()
}

#[test]
fn a_new_night_puts_moving_barrels_back_at_their_start_with_no_motion_and_no_sound() {
    const MOVING: [&str; 2] = ["Barrel1", "Barrel2"];
    // The oil ends after 2 seconds, so the night is lost while Barrel1 rolls.
    let mut game = Game::start_with(|app| {
        set_property(app, "Night", "glooms", 0.into());
        set_property(app, "Lantern", "oilPerSecond", 50.into());
    });
    game.app.add_system(Stage::Update, record_knocks);
    let starts = MOVING.map(|name| transform(&game, name));
    put(&mut game, "Warden", -7.0, OPEN_Z);
    lay(&mut game, "Barrel1", -5.0, OPEN_Z);
    game.walk(1.0, 0.0);
    game.run(2.0);
    assert!(game.message().contains("went out"), "{}", game.message());
    // Barrel2 falls for 0.8 s, so it is in the air when the new night starts.
    lift(&mut game, "Barrel2", 3.0);
    game.run(0.3);
    let before = MOVING.map(|name| game.position(name));
    game.run(FRAME);
    for (name, before) in MOVING.into_iter().zip(before) {
        let speed = game.position(name).distance(before) / FRAME;
        assert!(speed > 1.0, "{name} moves at {speed} m/s only");
    }
    take_knocks(&mut game);

    // Each frame from here draws the game between two fixed steps.
    game.draw_between_steps();
    game.start_again();
    for (name, start) in MOVING.into_iter().zip(&starts) {
        let drawn = Vec3::from(game.drawn(game.entity(name)).translation);
        assert!(
            drawn.distance(start.position) < 0.01,
            "the picture shows {name} at {drawn}"
        );
    }
    game.run(2.0);
    for (name, start) in MOVING.into_iter().zip(&starts) {
        let back = transform(&game, name);
        assert!(
            back.position.distance(start.position) < 0.01,
            "{name} is at {}",
            back.position
        );
        assert!(back.rotation.angle_between(start.rotation) < 0.01);
    }
    assert_eq!(take_knocks(&mut game), Vec::<f32>::new());
}
