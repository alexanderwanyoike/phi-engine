//! A person can see the debug line of each collider, joint and edge of cloth on a dark scene.

use phi_core::{Color, Entity, Transform2D, Vec2, World};
use phi_scene::{Body, BodyKind, CharacterBody, Collider2D, ColliderShape2D};

use super::collider_debug::{collect, JOINT_COLOUR};
use crate::cloth_edge::ClothEdge;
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
fn each_kind_of_line_has_its_own_bright_colour() {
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
    for (x, kind) in [
        (-2.0, ColliderKind::Dynamic { asleep: true }),
        (2.0, ColliderKind::Character),
    ] {
        assert!(colours_at(&lines, x)
            .iter()
            .all(|colour| *colour == kind.colour()));
    }

    let all = line_colours().map(|(_, colour)| colour);
    for (index, colour) in all.iter().enumerate() {
        assert!(luminance(*colour) >= MIN_LUMINANCE, "{colour:?} is dark");
        assert!(
            !all[..index].contains(colour),
            "{colour:?} is used two times"
        );
    }
}

/// The colour of each kind of line in the debug view: the colliders, the joints and the cloth.
fn line_colours() -> [(&'static str, Color); 9] {
    [
        ("static", ColliderKind::Static.colour()),
        ("dynamic", ColliderKind::Dynamic { asleep: false }.colour()),
        ("asleep", ColliderKind::Dynamic { asleep: true }.colour()),
        ("kinematic", ColliderKind::Kinematic.colour()),
        ("character", ColliderKind::Character.colour()),
        ("sensor", ColliderKind::Sensor.colour()),
        ("joint", JOINT_COLOUR),
        ("pinned cloth", ClothEdge::Pinned.colour()),
        ("free cloth", ClothEdge::Free.colour()),
    ]
}

/// The simulation of protanopia and deuteranopia at severity 1.0 in linear RGB, from Machado,
/// Oliveira and Fernandes, "A Physiologically-based Model for Simulation of Color Vision
/// Deficiency", IEEE TVCG 15(6), 2009.
const PROTANOPIA: [[f32; 3]; 3] = [
    [0.152286, 1.052583, -0.204868],
    [0.114503, 0.786281, 0.099216],
    [-0.003882, -0.048116, 1.051998],
];
const DEUTERANOPIA: [[f32; 3]; 3] = [
    [0.367322, 0.860646, -0.227968],
    [0.280085, 0.672501, 0.047413],
    [-0.011820, 0.042940, 0.968881],
];
const FULL_COLOUR: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
/// The smallest CIE76 colour difference of two kinds that a person can tell apart at a glance.
const MIN_DIFFERENCE: f32 = 10.0;

/// CIELAB with the D65 white point, from linear sRGB.
fn lab([red, green, blue]: [f32; 3]) -> [f32; 3] {
    let x = (0.4124 * red + 0.3576 * green + 0.1805 * blue) / 0.95047;
    let y = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
    let z = (0.0193 * red + 0.1192 * green + 0.9505 * blue) / 1.08883;
    let f = |t: f32| {
        const DELTA: f32 = 6.0 / 29.0;
        if t > DELTA.powi(3) {
            t.cbrt()
        } else {
            t / (3.0 * DELTA * DELTA) + 4.0 / 29.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

fn seen(vision: [[f32; 3]; 3], colour: Color) -> [f32; 3] {
    let rgb = colour.to_rgb_array();
    lab(vision.map(|row| {
        let channel: f32 = row
            .iter()
            .zip(rgb)
            .map(|(weight, value)| weight * value)
            .sum();
        channel.clamp(0.0, 1.0)
    }))
}

#[test]
fn a_person_with_a_red_green_colour_vision_deficiency_can_tell_the_lines_apart() {
    let kinds = line_colours();
    for (name, vision) in [
        ("full colour vision", FULL_COLOUR),
        ("protanopia", PROTANOPIA),
        ("deuteranopia", DEUTERANOPIA),
    ] {
        for (index, first) in kinds.iter().enumerate() {
            for second in &kinds[index + 1..] {
                let [a, b] = [first, second].map(|(_, colour)| seen(vision, *colour));
                let difference = a
                    .iter()
                    .zip(b)
                    .map(|(a, b)| (a - b).powi(2))
                    .sum::<f32>()
                    .sqrt();
                assert!(
                    difference >= MIN_DIFFERENCE,
                    "with {name}, {} and {} differ by only {difference}",
                    first.0,
                    second.0
                );
            }
        }
    }
}
