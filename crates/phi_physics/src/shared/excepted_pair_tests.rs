//! Two bodies with a collision exception do not push each other in the step.

use phi_core::Entity;
use phi_scene::{
    set_parent, Body, BodyKind, CollisionExceptions, Joint, JointKind, KeepTransform,
    PhysicsEventKind, PhysicsEvents,
};

use super::character_scene::box_shape;
use super::dim::rapier::pipeline::ActiveHooks;
use super::dim::{rapier_math, Collider, Vect};
use super::platform_scene::Ride;
use super::ray_query::{QueryOptions, RayQuery};
use super::shape_query::{ShapeCastQuery, ShapeOverlapQuery};

/// Two dynamic boxes that overlap by half of their width, in a world with no gravity. Their damping
/// lets them come to rest.
struct Pair {
    ride: Ride,
    boxes: [Entity; 2],
}

impl Pair {
    fn new() -> Self {
        let mut ride = Ride::with_no_platform();
        let boxes = [Vect::ZERO, Vect::X * 0.5].map(|position| dynamic_box(&mut ride, position));
        Self { ride, boxes }
    }

    fn with_exception() -> Self {
        let mut pair = Self::new();
        let exceptions = CollisionExceptions(vec![pair.boxes[1]]);
        pair.ride.world.insert_component(pair.boxes[0], exceptions);
        pair
    }

    fn step(&mut self, count: usize) {
        for _ in 0..count {
            self.ride.physics.prepare_step(&mut self.ride.world);
            self.ride.physics.step(&mut self.ride.world);
        }
    }

    fn distance(&mut self) -> f32 {
        let [first, second] = self
            .boxes
            .map(|entity| self.ride.transform(entity).position);
        first.distance(second)
    }

    fn flags(&self) -> Vec<bool> {
        let colliders = self.ride.physics.rapier.colliders.iter();
        colliders
            .map(|(_, collider)| {
                let hooks = collider.active_hooks();
                hooks.contains(ActiveHooks::FILTER_CONTACT_PAIRS)
            })
            .collect()
    }
}

fn dynamic_box(ride: &mut Ride, position: Vect) -> Entity {
    let entity = ride.wall(position, 0.5, 0.5);
    let dynamic = Body {
        kind: BodyKind::Dynamic,
        linear_damping: 4.0,
        angular_damping: 4.0,
        ..Default::default()
    };
    ride.world.insert_component(entity, dynamic);
    entity
}

#[test]
fn an_exception_stops_the_push_and_its_end_gives_it_back() {
    let mut pair = Pair::with_exception();
    pair.step(300);
    assert_eq!(pair.distance(), 0.5);
    let sleeps = |pair: &Pair| {
        let bodies = pair.boxes.map(|entity| pair.ride.physics.body(entity));
        bodies.iter().all(|body| body.unwrap().is_sleeping())
    };
    assert!(sleeps(&pair));

    let exceptions = pair
        .ride
        .world
        .remove_component::<CollisionExceptions>(pair.boxes[0]);
    pair.step(120);
    assert!(pair.distance() > 0.9, "{}", pair.distance());

    // The boxes touch and sleep. The exception must wake them too, so that they can fall in.
    pair.step(300);
    assert!(sleeps(&pair));
    pair.ride
        .world
        .insert_component(pair.boxes[0], exceptions.unwrap());
    pair.step(1);
    assert!(!sleeps(&pair));
}

/// A third body still pushes the two bodies of the pair.
#[test]
fn an_exception_is_only_for_its_pair() {
    let mut pair = Pair::with_exception();
    let third = dynamic_box(&mut pair.ride, Vect::X * -0.5);
    pair.step(120);
    let [first, third] = [pair.boxes[0], third].map(|entity| pair.ride.transform(entity).position);
    assert!(first.distance(third) > 0.9);
}

/// A new size makes a new collider.
#[test]
fn a_new_collider_of_the_pair_does_not_push() {
    let mut pair = Pair::with_exception();
    pair.step(1);
    for entity in pair.boxes {
        let collider = pair.ride.world.get_component_mut::<Collider>(entity);
        collider.unwrap().shape = box_shape(0.6, 0.6);
        pair.step(60);
        assert_eq!(pair.distance(), 0.5);
    }
}

#[test]
fn only_the_colliders_of_a_pair_have_the_hook_of_rapier() {
    let mut pair = Pair::new();
    pair.step(1);
    assert_eq!(pair.flags(), [false, false]);

    let mut pair = Pair::with_exception();
    dynamic_box(&mut pair.ride, Vect::X * 5.0);
    pair.step(1);
    assert_eq!(pair.flags(), [true, true, false]);
    pair.ride
        .world
        .remove_component::<CollisionExceptions>(pair.boxes[0]);
    pair.step(1);
    assert_eq!(pair.flags(), [false, false, false]);
}

/// The new box can get the index of the old one.
#[test]
fn an_exception_to_an_old_entity_does_nothing_to_a_new_one() {
    let mut pair = Pair::with_exception();
    pair.step(1);
    let old = pair.boxes[1];
    pair.ride.world.despawn(old);
    let new = dynamic_box(&mut pair.ride, Vect::X * 0.5);
    assert_eq!(new.index, old.index);
    pair.boxes[1] = new;
    pair.step(120);
    assert!(pair.distance() > 0.9, "{}", pair.distance());
}

#[test]
fn the_queries_of_the_game_and_a_sensor_find_both_bodies() {
    let mut pair = Pair::with_exception();
    let boxes = pair.boxes;
    let collider = pair.ride.world.get_component_mut::<Collider>(boxes[1]);
    collider.unwrap().sensor = true;
    pair.step(1);
    let events = &pair.ride.world.get_resource::<PhysicsEvents>().unwrap().0;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, PhysicsEventKind::TriggerEnter);

    let options = || QueryOptions {
        include_sensors: true,
        ..Default::default()
    };
    let physics = &mut pair.ride.physics;
    let overlap = ShapeOverlapQuery {
        shape: box_shape(0.1, 0.1),
        position: Vect::X * 0.25,
        options: options(),
    };
    assert_eq!(physics.intersect_shape("test", &overlap).unwrap(), boxes);
    for (direction, entity) in [(Vect::X, boxes[0]), (-Vect::X, boxes[1])] {
        let ray = || RayQuery {
            from: direction * -5.0,
            direction,
            max_distance: 10.0,
            options: options(),
        };
        let hit = physics.intersect_ray("test", &ray()).unwrap().unwrap();
        assert_eq!(hit.entity, entity);
        let cast = ShapeCastQuery {
            shape: box_shape(0.1, 0.1),
            ray: ray(),
        };
        let hit = physics.cast_shape("test", &cast).unwrap().unwrap();
        assert_eq!(hit.entity, entity);
    }
}

/// The sweep of Rapier for a fast body asks the same hook for a sensor.
#[test]
fn a_fast_body_gives_the_events_of_a_thin_sensor_of_its_pair() {
    let mut ride = Ride::with_no_platform();
    let gate = ride.wall(Vect::X * 3.0, 0.01, 2.0);
    let collider = ride.world.get_component_mut::<Collider>(gate);
    collider.unwrap().sensor = true;
    let body = dynamic_box(&mut ride, Vect::ZERO);
    ride.world
        .insert_component(body, CollisionExceptions(vec![gate]));
    ride.world.insert_component(gate, Body::default());
    let mut pair = Pair {
        ride,
        boxes: [body, gate],
    };
    pair.step(1);
    // The body crosses the sensor in one step.
    for (_, body) in pair.ride.physics.rapier.bodies.iter_mut() {
        if body.is_dynamic() {
            body.set_linvel(rapier_math::vector(Vect::X * 600.0), true);
        }
    }
    let mut kinds = Vec::new();
    for _ in 0..3 {
        pair.step(1);
        let events = &pair.ride.world.get_resource::<PhysicsEvents>().unwrap().0;
        kinds.extend(events.iter().map(|event| event.kind));
    }
    assert_eq!(
        kinds,
        [
            PhysicsEventKind::TriggerEnter,
            PhysicsEventKind::TriggerExit
        ]
    );
}

/// The body of the pair has its collider on a child entity.
#[test]
fn an_exception_covers_the_colliders_of_the_children() {
    let mut pair = Pair::with_exception();
    let body = pair.boxes[1];
    let collider = pair.ride.world.remove_component::<Collider>(body).unwrap();
    let child = pair.ride.wall(Vect::ZERO, 0.5, 0.5);
    pair.ride.world.insert_component(child, collider);
    set_parent(
        &mut pair.ride.world,
        child,
        Some(body),
        KeepTransform::Local,
    )
    .unwrap();
    pair.step(60);
    assert_eq!(pair.distance(), 0.5);
}

/// Without its own body, the child is a part of the body above it.
#[test]
fn a_joint_with_no_own_body_gives_no_pair() {
    let mut pair = Pair::new();
    let child = pair.ride.wall(Vect::ZERO, 0.5, 0.5);
    let joint = Joint {
        enabled: true,
        anchor: Default::default(),
        kind: JointKind::Fixed,
    };
    pair.ride.world.insert_component(child, joint);
    let parent = Some(pair.boxes[0]);
    set_parent(&mut pair.ride.world, child, parent, KeepTransform::Local).unwrap();
    pair.step(1);
    assert_eq!(pair.flags(), [false, false, false]);
}

/// As the parts of a physics rig: two kinematic bodies have no Rapier joint, but their joint still
/// gives a pair, so the pair never touches when one of them becomes dynamic.
#[test]
fn a_joint_of_two_kinematic_bodies_gives_a_pair() {
    let mut pair = Pair::new();
    let kinematic = Body {
        kind: BodyKind::Kinematic,
        ..Default::default()
    };
    for entity in pair.boxes {
        pair.ride.world.insert_component(entity, kinematic);
    }
    let joint = Joint {
        enabled: true,
        anchor: Default::default(),
        kind: JointKind::Fixed,
    };
    let [parent, child] = pair.boxes;
    pair.ride.world.insert_component(child, joint);
    set_parent(
        &mut pair.ride.world,
        child,
        Some(parent),
        KeepTransform::Local,
    )
    .unwrap();
    pair.step(1);
    assert_eq!(pair.flags(), [true, true]);
}
