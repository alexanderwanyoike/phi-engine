//! A person can see the debug line of each collider on a dark scene.

use phi_core::{Color, Entity, Transform2D, Vec2, World};
use phi_scene::{Body, BodyKind, CharacterBody, Collider2D, ColliderShape2D};

use super::collider_debug::collect;
use crate::collider_kind::ColliderKind;
use crate::{PhysicsSettings, PhysicsWorld2D};

/// The lowest relative luminance (WCAG) of a line that is easy to see on a dark scene.
const MIN_LUMINANCE: f32 = 0.3;

fn spawn_box(world: &mut World, center: Vec2, size: Vec2) -> Entity {
    let entity = world.spawn();
    world.insert_component(
        entity,
        Transform2D {
            position: center,
            ..Default::default()
        },
    );
    world.insert_component(
        entity,
        Collider2D {
            shape: ColliderShape2D::Rectangle {
                half_extents: size / 2.0,
            },
            ..Default::default()
        },
    );
    entity
}

/// A floor, a crate that fell on it and sleeps, and a character that stands beside the crate.
fn resting_scene() -> World {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        debug_view: true,
        ..Default::default()
    });
    spawn_box(&mut world, Vec2::new(0.0, -0.5), Vec2::new(8.0, 1.0));
    let crate_box = spawn_box(&mut world, Vec2::new(-2.0, 0.6), Vec2::ONE);
    world.insert_component(
        crate_box,
        Body {
            kind: BodyKind::Dynamic,
            ..Default::default()
        },
    );
    let character = spawn_box(&mut world, Vec2::new(2.0, 0.5), Vec2::ONE);
    world.insert_component(character, CharacterBody::default());

    let mut physics = PhysicsWorld2D::default();
    for _ in 0..600 {
        physics.step(&mut world);
    }
    assert!(physics.body(crate_box).unwrap().is_sleeping());
    world.insert_resource(physics);
    world
}

fn set_body(world: &mut World, entity: Entity, kind: BodyKind) {
    world.insert_component(
        entity,
        Body {
            kind,
            ..Default::default()
        },
    );
}

/// The colours of the lines that are near the centre `x`.
fn colours_at(lines: &[phi_scene::DebugLine2D], x: f32) -> Vec<Color> {
    lines
        .iter()
        .filter(|line| (line.start.x - x).abs() < 0.6 && (line.end.x - x).abs() < 0.6)
        .map(|line| line.color)
        .collect()
}

fn luminance(colour: Color) -> f32 {
    let [red, green, blue] = colour.to_rgb_array();
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

#[test]
fn the_lines_of_a_sleeping_crate_and_of_a_character_are_bright() {
    let world = resting_scene();
    let lines = collect(&world).unwrap().lines_2d;
    for (name, x) in [("sleeping crate", -2.0), ("character", 2.0)] {
        let colours = colours_at(&lines, x);
        assert!(!colours.is_empty(), "no line of the {name}");
        for colour in colours {
            assert!(
                luminance(colour) >= MIN_LUMINANCE,
                "the line of the {name} has the luminance {} ({colour:?})",
                luminance(colour)
            );
        }
    }
}

#[test]
fn each_kind_of_collider_has_its_own_bright_colour() {
    let mut world = resting_scene();
    let awake = spawn_box(&mut world, Vec2::new(-6.0, 3.0), Vec2::ONE);
    set_body(&mut world, awake, BodyKind::Dynamic);
    let kinematic = spawn_box(&mut world, Vec2::new(6.0, 3.0), Vec2::ONE);
    set_body(&mut world, kinematic, BodyKind::Kinematic);
    let sensor = spawn_box(&mut world, Vec2::new(0.0, 3.0), Vec2::ONE);
    set_body(&mut world, sensor, BodyKind::Dynamic);
    world
        .get_component_mut::<Collider2D>(sensor)
        .unwrap()
        .sensor = true;
    let wall = spawn_box(&mut world, Vec2::new(10.0, 3.0), Vec2::ONE);

    let lines = collect(&world).unwrap().lines_2d;
    let lines_at = |entity: Entity| {
        let x = world
            .get_component::<Transform2D>(entity)
            .unwrap()
            .position
            .x;
        colours_at(&lines, x)
    };
    let expected = [
        (wall, ColliderKind::Static),
        (awake, ColliderKind::Dynamic { asleep: false }),
        (kinematic, ColliderKind::Kinematic),
        (sensor, ColliderKind::Sensor),
    ];
    for (entity, kind) in expected {
        let colours = lines_at(entity);
        assert!(!colours.is_empty(), "no line of the {kind:?} collider");
        assert!(
            colours.iter().all(|colour| *colour == kind.colour()),
            "the {kind:?} collider has the colours {colours:?}"
        );
    }
    assert_eq!(
        colours_at(&lines, -2.0)[0],
        ColliderKind::Dynamic { asleep: true }.colour()
    );
    assert_eq!(colours_at(&lines, 2.0)[0], ColliderKind::Character.colour());

    let all = [
        ColliderKind::Static,
        ColliderKind::Dynamic { asleep: false },
        ColliderKind::Dynamic { asleep: true },
        ColliderKind::Kinematic,
        ColliderKind::Character,
        ColliderKind::Sensor,
    ]
    .map(ColliderKind::colour);
    for (index, colour) in all.iter().enumerate() {
        assert!(luminance(*colour) >= MIN_LUMINANCE, "{colour:?} is dark");
        assert!(
            !all[..index].contains(colour),
            "{colour:?} is used two times"
        );
    }
}
