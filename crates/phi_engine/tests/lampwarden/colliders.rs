//! The physics shapes of the courtyard, the warden and the Glooms have the sizes of their meshes.

use phi_core::{Entity, Tag, Vec2, Vec3};
use phi_physics::{PhysicsWorld3D, QueryOptions3D, RayHit3D, RayQuery3D};
use phi_scene::{CharacterBody, Collider3D, GlobalTransform3D, Mesh3D, MeshShape3D, MeshSource3D};

use crate::game::Game;
use crate::ground::{assert_on_the_ground, GLOOM_HALF_HEIGHT, WARDEN_HALF_HEIGHT};
use crate::safe_margin;

const TOLERANCE: f32 = 0.01;
/// The rays start this far from the surface that they look for.
const GAP: f32 = 2.0;

/// 4 walls, 2 planters, 3 crates, 3 barrels, the base of the hearth and the bases of 5 lamps.
const SOLIDS: usize = 18;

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

/// Checks the shape of `target` from its centre. `half` gives the half size along x and z. A
/// round shape also gets a ray at 45 degrees, which a box of the same size stops later.
fn assert_shape(
    game: &mut Game,
    target: Entity,
    center: Vec3,
    half: Vec2,
    round: bool,
    bottom: f32,
    top: f32,
) {
    let label = format!("{target:?} at {center}");
    let mut sides = vec![(Vec3::X, half.x), (Vec3::Z, half.y)];
    if round {
        sides.push((Vec3::new(1.0, 0.0, 1.0).normalize(), half.x));
    }
    for (direction, distance) in sides {
        let at_side = hit(
            game,
            target,
            center + direction * (distance + GAP),
            -direction,
        )
        .unwrap_or_else(|| panic!("a ray along {direction} misses {label}"));
        let found = (at_side.point - center).dot(direction);
        assert!(
            (found - distance).abs() < TOLERANCE,
            "the side of {label} along {direction} is {found} m from the centre, not {distance} m"
        );
    }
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

/// The character collides only with the obstacles and the ground, not with the warden or
/// another Gloom.
fn assert_character(game: &Game, entity: Entity, layer: &str) {
    let world = &game.app.world;
    assert!(world.get_component::<CharacterBody>(entity).is_some());
    let collider = world.get_component::<Collider3D>(entity).unwrap();
    assert_eq!(collider.layers, [layer]);
    assert_eq!(
        collider.mask,
        Some(vec!["obstacle".to_owned(), "ground".to_owned()])
    );
}

#[test]
fn each_solid_entity_has_a_physics_shape_with_the_size_of_its_mesh() {
    let mut game = Game::start_without_glooms();
    let solids: Vec<Entity> = game
        .app
        .world
        .query::<Tag>()
        .into_iter()
        .filter_map(|(entity, tag)| (tag.0 == "solid").then_some(entity))
        .collect();
    assert_eq!(solids.len(), SOLIDS);
    for entity in solids {
        let world = &game.app.world;
        let (scale, _, center) = world
            .get_component::<GlobalTransform3D>(entity)
            .unwrap()
            .0
            .to_scale_rotation_translation();
        let round = world.get_component::<Mesh3D>(entity).unwrap().source
            == MeshSource3D::Shape(MeshShape3D::Cylinder);
        let half = if round {
            Vec2::splat(scale.x.max(scale.z) / 2.0)
        } else {
            Vec2::new(scale.x, scale.z) / 2.0
        };
        let collider = world.get_component::<Collider3D>(entity);
        assert_eq!(
            collider.map(|collider| collider.layers.clone()),
            Some(vec!["obstacle".to_owned()]),
            "{entity:?}"
        );
        let half_height = scale.y / 2.0;
        assert_shape(
            &mut game,
            entity,
            center,
            half,
            round,
            center.y - half_height,
            center.y + half_height,
        );
    }
}

#[test]
fn the_warden_is_a_character_with_a_round_shape_from_the_ground_to_its_top() {
    let mut game = Game::start_without_glooms();
    let warden = game.entity("Warden");
    assert_character(&game, warden, "warden");
    let center = game.position("Warden");
    let (foot, top) = (center.y - WARDEN_HALF_HEIGHT, center.y + WARDEN_HALF_HEIGHT);
    assert_on_the_ground(
        center.y,
        WARDEN_HALF_HEIGHT,
        safe_margin(&game),
        "the warden",
    );
    assert_shape(
        &mut game,
        warden,
        center,
        Vec2::splat(0.45),
        true,
        foot,
        top,
    );
}

#[test]
fn each_gloom_is_a_character_with_a_round_shape_from_the_ground() {
    let mut game = Game::start();
    for number in 1..=3 {
        let name = format!("Gloom{number}");
        let gloom = game.entity(&name);
        assert_character(&game, gloom, "gloom");
        let center = game.position(&name);
        let margin = game
            .app
            .world
            .get_component::<CharacterBody>(gloom)
            .unwrap()
            .safe_margin;
        let (foot, top) = (center.y - GLOOM_HALF_HEIGHT, center.y + GLOOM_HALF_HEIGHT);
        assert_on_the_ground(center.y, GLOOM_HALF_HEIGHT, margin, &name);
        assert_shape(&mut game, gloom, center, Vec2::splat(0.45), true, foot, top);
    }
}

/// The ground is one box with no seam, so a character does not find an edge on it.
#[test]
fn the_ground_is_one_box_with_the_size_of_its_mesh() {
    let mut game = Game::start_without_glooms();
    let ground = game.entity("Ground");
    let world = &game.app.world;
    let (scale, _, center) = world
        .get_component::<GlobalTransform3D>(ground)
        .unwrap()
        .0
        .to_scale_rotation_translation();
    let collider = world.get_component::<Collider3D>(ground).unwrap();
    assert_eq!(collider.layers, ["ground"]);
    assert_eq!(collider.mask, None);
    let half = Vec2::new(scale.x, scale.z) / 2.0;
    assert_shape(&mut game, ground, center, half, false, -1.0, 0.0);
}
