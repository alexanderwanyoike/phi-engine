//! The physics shapes of the courtyard, the warden and the Glooms have the sizes of their meshes.

use phi_core::{Entity, Name, Vec3};
use phi_physics::{PhysicsWorld3D, QueryOptions3D, RayHit3D, RayQuery3D};
use phi_scene::{CharacterBody, Collider3D, GlobalTransform3D, Mesh3D, MeshShape3D, MeshSource3D};

use crate::game::Game;

const TOLERANCE: f32 = 0.01;
/// The rays start this far from the surface that they look for.
const GAP: f32 = 2.0;

/// The entities with an obstacle mesh. Each lamp stand and the hearth have a base.
const OBSTACLES: [&str; 14] = [
    "NorthWall",
    "SouthWall",
    "WestWall",
    "EastWall",
    "Planter7",
    "Planter8",
    "Crate1",
    "Crate2",
    "Crate4",
    "Barrel1",
    "Barrel2",
    "Barrel3",
    "HearthBase",
    "LampBase",
];

fn named(game: &Game, name: &str) -> Vec<Entity> {
    game.app
        .world
        .query::<Name>()
        .into_iter()
        .filter_map(|(entity, found)| (found.0 == name).then_some(entity))
        .collect()
}

/// The first collider of `target` on the ray. The ray ignores all other colliders, so that a
/// near crate or wall does not hide the target.
fn hit(game: &mut Game, target: Entity, from: Vec3, direction: Vec3) -> Option<RayHit3D> {
    let exclude = game
        .app
        .world
        .query::<Collider3D>()
        .into_iter()
        .map(|(entity, _)| entity)
        .filter(|&entity| entity != target)
        .collect();
    let mut physics = game.app.world.remove_resource::<PhysicsWorld3D>().unwrap();
    physics.prepare_queries(&game.app.world);
    let query = RayQuery3D {
        from,
        direction,
        max_distance: 2.0 * GAP,
        options: QueryOptions3D {
            exclude,
            ..Default::default()
        },
    };
    let hit = physics.intersect_ray("collider size test", &query).unwrap();
    game.app.world.insert_resource(physics);
    hit.filter(|hit| hit.entity == target)
}

/// Checks the side at `x`, the top at `top` and the bottom at `bottom` of the shape of `target`.
fn assert_shape(game: &mut Game, target: Entity, center: Vec3, side: f32, bottom: f32, top: f32) {
    let label = format!("{target:?} at {center}");
    let at_side = hit(game, target, center + Vec3::X * (side + GAP), Vec3::NEG_X)
        .unwrap_or_else(|| panic!("a ray from the side misses {label}"));
    assert!(
        (at_side.point.x - center.x - side).abs() < TOLERANCE,
        "the side of {label} is at x {}, not {}",
        at_side.point.x,
        center.x + side
    );
    let at_top = hit(
        game,
        target,
        Vec3::new(center.x, top + GAP, center.z),
        Vec3::NEG_Y,
    )
    .unwrap_or_else(|| panic!("a ray from above misses {label}"));
    assert!(
        (at_top.point.y - top).abs() < TOLERANCE,
        "the top of {label} is at {}, not {top}",
        at_top.point.y
    );
    let at_bottom = hit(
        game,
        target,
        Vec3::new(center.x, bottom - GAP, center.z),
        Vec3::Y,
    )
    .unwrap_or_else(|| panic!("a ray from below misses {label}"));
    assert!(
        (at_bottom.point.y - bottom).abs() < TOLERANCE,
        "the bottom of {label} is at {}, not {bottom}",
        at_bottom.point.y
    );
}

/// The character collides only with the obstacles, not with the warden or another Gloom.
fn assert_character(game: &Game, entity: Entity, layer: &str) {
    let world = &game.app.world;
    assert!(world.get_component::<CharacterBody>(entity).is_some());
    let collider = world.get_component::<Collider3D>(entity).unwrap();
    assert_eq!(collider.layers, [layer]);
    assert_eq!(collider.mask, Some(vec!["obstacle".to_owned()]));
}

#[test]
fn each_obstacle_has_a_physics_shape_with_the_size_of_its_mesh() {
    let mut game = Game::start_without_glooms();
    for name in OBSTACLES {
        let entities = named(&game, name);
        assert!(!entities.is_empty(), "the scene has no {name}");
        for entity in entities {
            let world = &game.app.world;
            let (scale, _, center) = world
                .get_component::<GlobalTransform3D>(entity)
                .unwrap()
                .0
                .to_scale_rotation_translation();
            let round = world.get_component::<Mesh3D>(entity).unwrap().source
                == MeshSource3D::Shape(MeshShape3D::Cylinder);
            let side = if round {
                scale.x.max(scale.z) / 2.0
            } else {
                scale.x / 2.0
            };
            let collider = world.get_component::<Collider3D>(entity);
            assert_eq!(
                collider.map(|collider| collider.layers.clone()),
                Some(vec!["obstacle".to_owned()]),
                "{name}"
            );
            let half_height = scale.y / 2.0;
            assert_shape(
                &mut game,
                entity,
                center,
                side,
                center.y - half_height,
                center.y + half_height,
            );
        }
    }
}

#[test]
fn the_warden_is_a_character_with_a_round_shape_from_the_ground_to_its_top() {
    let mut game = Game::start_without_glooms();
    let warden = game.entity("Warden");
    assert_character(&game, warden, "warden");
    let center = game.position("Warden");
    assert_shape(&mut game, warden, center, 0.45, 0.0, 1.4);
}

#[test]
fn each_gloom_is_a_character_with_a_round_shape_from_the_ground() {
    let mut game = Game::start();
    for number in 1..=3 {
        let name = format!("Gloom{number}");
        let gloom = game.entity(&name);
        assert_character(&game, gloom, "gloom");
        let center = game.position(&name);
        assert_shape(&mut game, gloom, center, 0.45, 0.0, 1.5);
    }
}
