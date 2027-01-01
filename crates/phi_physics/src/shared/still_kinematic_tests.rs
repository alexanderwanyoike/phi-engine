//! A kinematic body that stands still lets the bodies on it sleep, at each turn and place.

use phi_core::{Entity, World};
use phi_scene::{Body, BodyKind};

use super::character_scene::{box_shape, tilt, FIXED_DT};
use super::dim::rapier::dynamics::RigidBody;
use super::dim::{rotate, Collider, Transform, Vect};
use super::physics_world::PhysicsWorld;
use crate::PhysicsSettings;

const TURNS: [f32; 3] = [0.0, 45.0, 160.0];
const PLACES: [[f32; 2]; 3] = [[0.0, 0.0], [3.7, -1.3], [-151.3, 42.9]];
/// Rapier lets a body sleep after 30 steps at rest. The box also needs some steps to come to rest.
const REST_STEPS: usize = 120;

/// A box on a kinematic platform. Gravity goes into the top of the platform, so the box does not
/// slide.
struct Rest {
    world: World,
    physics: PhysicsWorld,
    platform: Entity,
    crate_box: Entity,
    case: String,
}

impl Rest {
    fn new(degrees: f32, [x, y]: [f32; 2]) -> Self {
        let rotation = tilt(degrees.to_radians());
        let up = rotate(rotation, Vect::Y);
        let place = Vect::X * x + Vect::Y * y;
        let mut world = World::new();
        let mut settings = PhysicsSettings::default();
        [settings.gravity.x, settings.gravity.y] = [-9.81 * up.x, -9.81 * up.y];
        [settings.gravity_2d.x, settings.gravity_2d.y] = [-9.81 * up.x, -9.81 * up.y];
        world.insert_resource(settings);
        let mut spawn = |position, half_width, kind| {
            let entity = world.spawn();
            let transform = Transform {
                position,
                rotation,
                ..Default::default()
            };
            world.insert_component(entity, transform);
            let collider = Collider {
                shape: box_shape(half_width, 0.5),
                ..Default::default()
            };
            world.insert_component(entity, collider);
            let body = Body {
                kind,
                ..Default::default()
            };
            world.insert_component(entity, body);
            entity
        };
        let platform = spawn(place, 4.0, BodyKind::Kinematic);
        let crate_box = spawn(place + up, 0.5, BodyKind::Dynamic);
        Self {
            world,
            physics: PhysicsWorld::default(),
            platform,
            crate_box,
            case: format!("{degrees} degrees at ({x}, {y})"),
        }
    }

    fn each() -> impl Iterator<Item = Self> {
        TURNS
            .into_iter()
            .flat_map(|degrees| PLACES.map(|place| Self::new(degrees, place)))
    }

    /// One fixed step in which a script moves the platform.
    fn step(&mut self, motion: Vect) {
        self.physics.prepare_step(&mut self.world);
        let platform = self.world.get_component_mut::<Transform>(self.platform);
        platform.unwrap().position += motion;
        self.physics.step(&mut self.world);
    }

    fn rest(&mut self) {
        for _ in 0..REST_STEPS {
            self.step(Vect::ZERO);
        }
    }

    fn body(&self, entity: Entity) -> &RigidBody {
        self.physics.body(entity).unwrap()
    }

    fn sleeps(&self) -> [bool; 2] {
        [self.platform, self.crate_box].map(|entity| self.body(entity).is_sleeping())
    }

    fn platform_velocity(&self) -> Vect {
        Vect::from_array(self.body(self.platform).linvel().to_array())
    }
}

#[test]
fn a_box_on_a_still_platform_sleeps_at_each_turn_and_place() {
    let awake: Vec<_> = Rest::each()
        .filter_map(|mut rest| {
            rest.rest();
            (rest.sleeps() != [true, true]).then_some(rest.case)
        })
        .collect();
    assert!(awake.is_empty(), "awake: {awake:#?}");
}

#[test]
fn a_platform_that_starts_to_move_wakes_the_box() {
    for mut rest in Rest::each() {
        rest.rest();
        assert_eq!(rest.sleeps(), [true, true], "{}", rest.case);
        rest.step(Vect::X * 0.01);
        assert_eq!(rest.sleeps(), [false, false], "{}", rest.case);
    }
}

#[test]
fn a_box_on_a_very_slow_platform_stays_awake() {
    let slow = Vect::X * 0.001 * FIXED_DT;
    // The platform that moves in some steps only does not stand still for the time to sleep.
    for steps_of_a_move in [1, 20] {
        let mut rest = Rest::new(160.0, [3.7, -1.3]);
        for step in 0..600 {
            let moves = step % steps_of_a_move == 0;
            rest.step(if moves { slow } else { Vect::ZERO });
            assert_eq!(rest.sleeps(), [false, false], "step {step}");
        }
        assert!(rest.body(rest.platform).translation().x > 3.7);
    }
}

#[test]
fn a_box_on_a_platform_that_teleports_in_each_step_stays_awake() {
    let mut rest = Rest::new(160.0, [3.7, -1.3]);
    for step in 0..600 {
        let platform = rest.world.get_component_mut::<Transform>(rest.platform);
        platform.unwrap().position += Vect::X * 0.001 * FIXED_DT;
        rest.step(Vect::ZERO);
        assert_eq!(rest.sleeps(), [false, false], "step {step}");
    }
}

#[test]
fn a_platform_that_moves_for_one_step_gets_its_velocity_and_then_none() {
    for mut rest in Rest::each() {
        rest.rest();
        rest.step(Vect::X * 0.05);
        let speed = Vect::X * 0.05 / FIXED_DT;
        let velocity = rest.platform_velocity();
        assert!(velocity.abs_diff_eq(speed, 0.01), "{velocity}");
        rest.step(Vect::ZERO);
        let velocity = rest.platform_velocity();
        assert!(velocity.abs_diff_eq(Vect::ZERO, 0.001), "{velocity}");
        rest.rest();
        assert_eq!(rest.platform_velocity(), Vect::ZERO, "{}", rest.case);
    }
}

#[test]
fn a_still_body_that_becomes_dynamic_needs_its_own_time_to_sleep() {
    let mut rest = Rest::new(160.0, [3.7, -1.3]);
    let along = rotate(tilt(160.0_f32.to_radians()), Vect::X) * 0.01;
    // The box moves on the platform and keeps it awake, so the platform has no time left to wait.
    for step in 0..REST_STEPS {
        let crate_box = rest.world.get_component_mut::<Transform>(rest.crate_box);
        crate_box.unwrap().position += if step % 2 == 0 { along } else { -along };
        rest.step(Vect::ZERO);
    }
    let platform = rest.body(rest.platform);
    assert!(!platform.is_sleeping());
    assert_eq!(platform.activation().time_until_sleep, 0.0);

    rest.world.despawn(rest.crate_box);
    let platform = rest.world.get_component_mut::<Body>(rest.platform);
    platform.unwrap().kind = BodyKind::Dynamic;
    for step in 0..60 {
        rest.step(Vect::ZERO);
        assert!(!rest.body(rest.platform).is_sleeping(), "step {step}");
    }
    assert!(rest.platform_velocity().length() > 9.0);
}
