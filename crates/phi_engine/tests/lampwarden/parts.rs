//! The parts of the warden and of the Glooms, such as a hat or an eye, stay at their places on
//! their owner in each drawn frame, also between two fixed steps.

use glam::Affine3A;
use phi_core::{Entity, Name, Vec3};
use phi_scene::GlobalTransform3D;

use crate::game::{Game, FRAME};
use crate::project::set_property;

const TOLERANCE: f32 = 1e-4;
/// The height of the root of a Gloom, as in `Gloom.ts`.
const GLOOM_HEIGHT: f32 = 0.75;

/// A part, its offset in the turned frame of its owner, and its world scale.
struct Part {
    name: &'static str,
    offset: Vec3,
    scale: Vec3,
}

const fn part(name: &'static str, offset: [f32; 3], scale: [f32; 3]) -> Part {
    Part {
        name,
        offset: Vec3::from_array(offset),
        scale: Vec3::from_array(scale),
    }
}

const WARDEN_PARTS: [Part; 6] = [
    part("WardenShade", [0.0, -0.645, 0.0], [1.25, 0.02, 1.25]),
    part("WardenHead", [0.0, 0.62, 0.0], [0.46, 0.5, 0.46]),
    part("WardenBrim", [0.0, 0.83, 0.0], [0.98, 0.07, 0.98]),
    part("WardenHat", [0.0, 1.08, 0.0], [0.6, 0.5, 0.6]),
    part("WardenStaff", [0.62, 0.1, 0.18], [0.07, 1.7, 0.07]),
    part("Lantern", [0.62, 0.92, 0.3], [0.27, 0.34, 0.27]),
];

/// The parts on the body of each Gloom. The name of the Gloom goes before the name of each part.
const GLOOM_PARTS: [Part; 5] = [
    part("Hood", [0.0, 0.62, -0.06], [0.9, 0.95, 0.9]),
    part("Robe", [0.0, -0.26, 0.0], [1.15, 0.85, 1.15]),
    part("Shade", [0.0, -0.7, 0.0], [1.2, 0.02, 1.2]),
    part("Eye", [-0.18, 0.2, 0.42], [0.15, 0.22, 0.1]),
    part("Eye", [0.18, 0.2, 0.42], [0.15, 0.22, 0.1]),
];

fn named(game: &Game, name: &str) -> Vec<Entity> {
    game.app
        .world
        .query::<Name>()
        .into_iter()
        .filter_map(|(entity, found)| (found.0 == name).then_some(entity))
        .collect()
}

fn drawn(game: &Game, entity: Entity) -> Affine3A {
    game.app
        .world
        .get_component::<GlobalTransform3D>(entity)
        .unwrap()
        .0
}

/// True if the drawn part is at the offset of `part` on the drawn owner, with its turn and scale.
fn is_on(game: &Game, owner: Entity, entity: Entity, part: &Part) -> bool {
    let (_, owner_rotation, owner_position) = drawn(game, owner).to_scale_rotation_translation();
    let (scale, rotation, position) = drawn(game, entity).to_scale_rotation_translation();
    let offset = owner_rotation.inverse() * (position - owner_position);
    offset.distance(part.offset) < TOLERANCE
        && (rotation.abs_diff_eq(owner_rotation, TOLERANCE)
            || rotation.abs_diff_eq(-owner_rotation, TOLERANCE))
        && scale.distance(part.scale) < TOLERANCE
}

/// Each part has the name of `prefix` and then its own name.
fn assert_parts_on(game: &Game, owner: &str, prefix: &str, parts: &[Part], when: &str) {
    let owner_entity = game.entity(owner);
    for part in parts {
        let name = format!("{prefix}{}", part.name);
        assert!(
            named(game, &name)
                .into_iter()
                .any(|entity| is_on(game, owner_entity, entity, part)),
            "{name} is not at its place on {owner} {when}: {:?}, owner {:?}",
            named(game, &name)
                .into_iter()
                .map(|entity| drawn(game, entity).to_scale_rotation_translation())
                .collect::<Vec<_>>(),
            drawn(game, owner_entity).to_scale_rotation_translation(),
        );
    }
}

fn gloom_names(game: &Game) -> Vec<String> {
    (1..)
        .map(|number| format!("Gloom{number}"))
        .take_while(|name| !named(game, name).is_empty())
        .collect()
}

#[test]
fn the_parts_of_the_warden_stay_on_it_while_it_walks_turns_and_stands() {
    let mut game = Game::start_without_glooms();
    assert_parts_on(&game, "Warden", "", &WARDEN_PARTS, "at the start");
    game.draw_between_steps();

    for (x, z) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.5), (0.0, -1.0), (0.0, 0.0)] {
        game.walk(x, z);
        for frame in 0..30 {
            game.run(FRAME);
            let when = format!("in frame {frame} of the walk to ({x}, {z})");
            assert_parts_on(&game, "Warden", "", &WARDEN_PARTS, &when);
        }
    }
}

#[test]
fn the_parts_of_a_gloom_stay_on_it_in_each_frame_while_it_bobs_and_turns() {
    let mut game = Game::start();
    game.draw_between_steps();
    game.run(0.5);
    let glooms = gloom_names(&game);
    assert!(!glooms.is_empty(), "the night has no Glooms");

    // The warden walks to the gate of Gloom3, so that Gloom3 sees it and turns to hunt it.
    game.walk(-0.5, 0.8);
    let mut largest_turn: f32 = 0.0;
    for frame in 0..60 {
        game.run(FRAME);
        for gloom in &glooms {
            let when = format!("in frame {frame}");
            assert_parts_on(&game, &format!("{gloom}Body"), gloom, &GLOOM_PARTS, &when);
            let (_, rotation, _) = drawn(&game, game.entity(gloom)).to_scale_rotation_translation();
            largest_turn = largest_turn.max(rotation.w.abs().min(1.0).acos() * 2.0);
        }
    }
    assert!(largest_turn > 0.5, "no Gloom turned: {largest_turn} rad");
}

#[test]
fn each_gloom_of_a_new_night_has_one_set_of_parts() {
    let mut game = Game::start_with(|app| set_property(app, "Lantern", "oilPerSecond", 40.into()));
    // The hearth refills the lantern, so the warden walks away from it.
    game.walk_to("Lamp2", 3.0);
    game.run(4.0);
    assert!(game.message().contains("went out"), "{}", game.message());
    let before = gloom_names(&game);
    assert!(!before.is_empty(), "the lost night has no Glooms");

    game.start_again();
    game.run(0.5);
    assert!(game.is_playing_night(1), "{}", game.screen());

    let glooms = gloom_names(&game);
    assert_eq!(glooms, before);
    for gloom in &glooms {
        assert_eq!(named(&game, gloom).len(), 1, "{gloom}");
        for part in &GLOOM_PARTS {
            let count = GLOOM_PARTS
                .iter()
                .filter(|other| other.name == part.name)
                .count();
            let name = format!("{gloom}{}", part.name);
            assert_eq!(named(&game, &name).len(), count, "{name}");
        }
    }
}

#[test]
fn the_drawn_body_of_a_gloom_bobs_and_its_root_stays_at_its_height() {
    let mut game = Game::start();
    game.draw_between_steps();
    game.run(0.5);
    let glooms = gloom_names(&game);
    assert!(!glooms.is_empty(), "the night has no Glooms");

    for gloom in &glooms {
        let body = game.entity(&format!("{gloom}Body"));
        let root = game.entity(gloom);
        let (mut lowest, mut highest) = (f32::MAX, f32::MIN);
        // A bob takes about 2.1 s, so 1.5 s has more than half of it.
        for frame in 0..90 {
            game.run(FRAME);
            let height = game.position(gloom).y;
            assert!(
                (height - GLOOM_HEIGHT).abs() < TOLERANCE,
                "in frame {frame} the root of {gloom} is at a height of {height}"
            );
            let drawn_body = drawn(&game, body).translation;
            let drawn_root = drawn(&game, root).translation;
            assert!(
                (drawn_body.x - drawn_root.x).abs() < TOLERANCE
                    && (drawn_body.z - drawn_root.z).abs() < TOLERANCE,
                "in frame {frame} the body of {gloom} is not on its root"
            );
            lowest = lowest.min(drawn_body.y);
            highest = highest.max(drawn_body.y);
        }
        let bob = highest - lowest;
        assert!(bob > 0.1 && bob < 0.17, "the body of {gloom} bobs by {bob}");
    }
}
