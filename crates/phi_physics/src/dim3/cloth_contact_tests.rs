//! The surface collider of a soft body of cloth: its layers and its mask.

use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{CharacterBody, Collider3D, ColliderShape3D, CollisionLayerNames, PhysicsEvents};

use super::cloth_tests::{model, piece, pieces, step, COLLAR};
use crate::{
    CharacterMove3D, PhysicsWorld3D, QueryOptions3D, RayQuery3D, ShapeCastQuery3D,
    ShapeOverlapQuery3D,
};

/// The top of a box below the collar, where the strip falls.
const SHELF_TOP: f32 = COLLAR.y - 0.15;

pub(super) fn world_with_layers() -> World {
    let mut world = World::new();
    let names = ["world", "cloth", "other"].map(str::to_owned).to_vec();
    world.insert_resource(CollisionLayerNames::new(names).unwrap());
    world
}

fn spawn_box(world: &mut World, center: Vec3, half_extents: Vec3, layer: &str) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, Transform3D::from_xyz(center.x, center.y, center.z));
    world.insert_component(
        entity,
        Collider3D {
            shape: ColliderShape3D::Box { half_extents },
            layers: vec![layer.to_owned()],
            ..Default::default()
        },
    );
    entity
}

/// A strip with the layer `cloth` and the mask `mask`, which falls onto a shelf of the layer
/// `world`. Gives the lowest particle after one second.
fn fall_on_shelf(mask: &str) -> f32 {
    let mut world = world_with_layers();
    let half = Vec3::new(0.6, 0.05, 0.6);
    spawn_box(
        &mut world,
        Vec3::new(0.0, SHELF_TOP - half.y, 0.0),
        half,
        "world",
    );
    let root = model(&mut world, |root| {
        let mut strip = piece("strip", root, Vec3::ZERO);
        strip.layers = vec!["cloth".to_owned()];
        strip.mask = Some(vec![mask.to_owned()]);
        vec![strip]
    });
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 60);
    let positions = &pieces(&world, root)[0].positions;
    positions
        .iter()
        .map(|place| place.y)
        .fold(f32::MAX, f32::min)
}

#[test]
fn a_strip_touches_a_collider_on_its_mask_and_not_one_off_it() {
    let lowest = fall_on_shelf("world");
    assert!(
        lowest > SHELF_TOP,
        "the strip on the shelf goes down to {lowest}"
    );
    let lowest = fall_on_shelf("other");
    assert!(
        lowest < SHELF_TOP - 0.05,
        "the strip through the shelf goes down to {lowest}"
    );
}

const THROUGH: Vec3 = Vec3::new(-1.0, COLLAR.y - 0.1, 0.05);

/// A strip that hangs from the collar after one second, with a particle on the line of `THROUGH`
/// along +X near x = 0.
fn hanging_strip(world: &mut World) -> (PhysicsWorld3D, Entity) {
    let root = model(world, |root| vec![piece("strip", root, Vec3::ZERO)]);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, world, 60);
    let on_line = pieces(world, root)[0].positions.iter().any(|place| {
        let off_line = Vec3::new(0.0, place.y - THROUGH.y, place.z - THROUGH.z);
        place.x.abs() < 0.05 && off_line.length() < 0.03
    });
    assert!(on_line, "the strip is on the line of the queries");
    physics.prepare_queries(world);
    (physics, root)
}

fn ray() -> RayQuery3D {
    RayQuery3D {
        from: THROUGH,
        direction: Vec3::X,
        max_distance: 2.0,
        options: QueryOptions3D::default(),
    }
}

#[test]
fn a_ray_through_a_tail_does_not_see_it() {
    let mut world = World::new();
    let (mut physics, _) = hanging_strip(&mut world);
    assert_eq!(physics.intersect_ray("test", &ray()).unwrap(), None);
}

#[test]
fn a_shape_cast_through_a_tail_does_not_see_it() {
    let mut world = World::new();
    let (mut physics, _) = hanging_strip(&mut world);
    let query = ShapeCastQuery3D {
        shape: ColliderShape3D::Sphere { radius: 0.02 },
        ray: ray(),
    };
    assert_eq!(physics.cast_shape("test", &query).unwrap(), None);
}

#[test]
fn an_overlap_on_a_tail_does_not_see_it() {
    let mut world = World::new();
    let (mut physics, _) = hanging_strip(&mut world);
    let query = ShapeOverlapQuery3D {
        shape: ColliderShape3D::Sphere { radius: 0.1 },
        position: Vec3::new(0.0, COLLAR.y - 0.1, 0.05),
        options: QueryOptions3D::default(),
    };
    assert_eq!(physics.intersect_shape("test", &query).unwrap(), Vec::new());
}

#[test]
fn a_character_that_moves_through_a_tail_does_not_see_it() {
    let mut world = World::new();
    let character = world.spawn();
    world.insert_component(
        character,
        Transform3D::from_xyz(THROUGH.x, THROUGH.y, THROUGH.z),
    );
    world.insert_component(character, CharacterBody::default());
    let capsule = ColliderShape3D::Capsule {
        radius: 0.05,
        height: 0.15,
    };
    world.insert_component(
        character,
        Collider3D {
            shape: capsule,
            ..Default::default()
        },
    );
    let (mut physics, _) = hanging_strip(&mut world);
    let mut position = THROUGH;
    for _ in 0..10 {
        let movement = physics
            .move_and_slide(&CharacterMove3D {
                entity: character,
                position,
                rotation: Quat::IDENTITY,
                velocity: Vec3::X * 12.0,
                settings: CharacterBody::default(),
                fixed_dt: 1.0 / 60.0,
            })
            .unwrap();
        assert!(movement.collisions.is_empty(), "{:?}", movement.collisions);
        position = movement.position;
    }
    assert!(position.x > 0.9, "the character stops at {position}");
}

#[test]
fn a_trigger_zone_gives_no_event_for_a_tail() {
    let mut world = World::new();
    let zone = world.spawn();
    world.insert_component(zone, Transform3D::from_xyz(0.0, COLLAR.y - 0.1, 0.05));
    let shape = ColliderShape3D::Box {
        half_extents: Vec3::splat(0.3),
    };
    world.insert_component(
        zone,
        Collider3D {
            shape,
            sensor: true,
            ..Default::default()
        },
    );
    let root = model(&mut world, |root| vec![piece("strip", root, Vec3::ZERO)]);
    let mut physics = PhysicsWorld3D::default();
    for _ in 0..60 {
        physics.prepare_step(&mut world);
        physics.step(&mut world);
        let events = &world.get_resource::<PhysicsEvents>().unwrap().0;
        assert!(
            events
                .iter()
                .all(|event| event.first != root && event.second != root),
            "{events:?}"
        );
    }
}

const CAPSULE_RADIUS: f32 = 0.06;
const CAPSULE_HALF_HEIGHT: f32 = 0.15;
/// On the free rows of the strip that hangs from the collar, below its pinned row.
const CAPSULE_AT: Vec3 = Vec3::new(0.0, COLLAR.y - 0.25, 0.05);

/// A character with the layer `world` whose capsule stands on the hanging strip.
pub(super) fn spawn_character(world: &mut World, at: Vec3) -> Entity {
    let character = world.spawn();
    world.insert_component(character, Transform3D::from_xyz(at.x, at.y, at.z));
    world.insert_component(character, CharacterBody::default());
    let shape = ColliderShape3D::Capsule {
        radius: CAPSULE_RADIUS,
        height: 2.0 * (CAPSULE_HALF_HEIGHT + CAPSULE_RADIUS),
    };
    let layers = vec!["world".to_owned()];
    world.insert_component(
        character,
        Collider3D {
            shape,
            layers,
            ..Default::default()
        },
    );
    character
}

/// The deepest particle centre inside the capsule at `at`, below 0 when it is inside.
fn depth_in_capsule(positions: &[Vec3], at: Vec3) -> f32 {
    positions
        .iter()
        .map(|&place| {
            let along = (place.y - at.y).clamp(-CAPSULE_HALF_HEIGHT, CAPSULE_HALF_HEIGHT);
            place.distance(at + Vec3::Y * along) - CAPSULE_RADIUS
        })
        .fold(f32::MAX, f32::min)
}

/// A strip of the layer `cloth` with the mask `world` on a model below `carrier`.
fn strip_below(world: &mut World, carrier: Option<Entity>) -> Entity {
    let root = model(world, |root| {
        let mut strip = piece("strip", root, Vec3::ZERO);
        strip.layers = vec!["cloth".to_owned()];
        strip.mask = Some(vec!["world".to_owned()]);
        vec![strip]
    });
    if let Some(carrier) = carrier {
        phi_scene::set_parent(world, root, Some(carrier), phi_scene::KeepTransform::World).unwrap();
    }
    root
}

#[test]
fn cloth_touches_the_capsule_of_another_character_and_not_of_its_own() {
    let mut world = world_with_layers();
    let own = spawn_character(&mut world, CAPSULE_AT);
    let root = strip_below(&mut world, Some(own));
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 60);
    let depth = depth_in_capsule(&pieces(&world, root)[0].positions, CAPSULE_AT);
    assert!(
        depth < -0.03,
        "the strip goes only {depth} into its own capsule"
    );

    let mut world = world_with_layers();
    spawn_character(&mut world, CAPSULE_AT);
    let root = strip_below(&mut world, None);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 60);
    let depth = depth_in_capsule(&pieces(&world, root)[0].positions, CAPSULE_AT);
    assert!(
        depth > -0.005,
        "the strip goes {depth} into another capsule"
    );
}

#[test]
fn cloth_that_a_script_moves_below_another_character_touches_its_old_one() {
    let mut world = world_with_layers();
    let old = spawn_character(&mut world, CAPSULE_AT);
    let new = spawn_character(&mut world, CAPSULE_AT + Vec3::X * 3.0);
    let root = strip_below(&mut world, Some(old));
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 60);
    let depth = depth_in_capsule(&pieces(&world, root)[0].positions, CAPSULE_AT);
    assert!(
        depth < -0.03,
        "the strip goes only {depth} into its own capsule"
    );
    phi_scene::set_parent(&mut world, root, Some(new), phi_scene::KeepTransform::World).unwrap();
    step(&mut physics, &mut world, 60);
    let depth = depth_in_capsule(&pieces(&world, root)[0].positions, CAPSULE_AT);
    assert!(
        depth > -0.005,
        "the strip goes {depth} into its old capsule"
    );
}

#[test]
fn cloth_that_sleeps_in_its_capsule_wakes_when_a_script_moves_it_below_another_character() {
    let mut world = world_with_layers();
    let old = spawn_character(&mut world, CAPSULE_AT);
    let new = spawn_character(&mut world, CAPSULE_AT + Vec3::X * 3.0);
    let root = strip_below(&mut world, Some(old));
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 180);
    let still = pieces(&world, root)[0].positions.clone();
    step(&mut physics, &mut world, 1);
    assert_eq!(pieces(&world, root)[0].positions, still, "the strip sleeps");
    phi_scene::set_parent(&mut world, root, Some(new), phi_scene::KeepTransform::World).unwrap();
    step(&mut physics, &mut world, 60);
    let depth = depth_in_capsule(&pieces(&world, root)[0].positions, CAPSULE_AT);
    assert!(depth > -0.005, "the strip stays {depth} in its old capsule");
}
