//! A platform and the character below it teleport together. The character then goes with the
//! platform, and gets no velocity from the jump.

use phi_core::Entity;
use phi_scene::{set_parent, Body, BodyKind, CharacterBody, Joint, JointKind, KeepTransform};

use super::character_scene::{box_shape, tilt};
use super::dim::{rapier_math, rotate, ColliderShape, PhysicsTeleport, Transform, Vect};
use super::platform_scene::{assert_near, Gravity, Ride, Rider, MARGIN};
use super::wide_floor_tests::shapes;

const SPEED: f32 = 3.0;
const JUMP: f32 = 6.0;
/// The place of the character, from the center of the platform.
const START: f32 = 1.0;
const TURN: f32 = 0.2;

fn far() -> Vect {
    Vect::X * 40.0 + Vect::Y * 7.0
}

/// A character that rests on the platform above it.
struct Passenger {
    ride: Ride,
    rider: Rider,
    case: String,
}

impl Passenger {
    fn new(shape: &ColliderShape, case: &str) -> Self {
        let mut ride = Ride::new();
        let rider = ride.rider(shape, Gravity::Never, START);
        let platform = ride.platform;
        let mut passenger = Self {
            ride,
            rider,
            case: format!("{shape:?} with {case}"),
        };
        passenger.set_parent(platform);
        passenger.rest();
        passenger
    }

    fn set_parent(&mut self, parent: Entity) {
        let world = &mut self.ride.world;
        set_parent(world, self.rider.entity, Some(parent), KeepTransform::World).unwrap();
        self.ride.physics.prepare_queries(&self.ride.world);
    }

    /// The bodies rest, so each later velocity comes from the jump.
    fn rest(&mut self) {
        self.ride.steps(&mut self.rider, 5, Vect::ZERO);
        assert!(self.rider.is_on_floor(), "{}", self.case);
    }

    fn walk(&mut self) {
        self.ride.move_rider(&mut self.rider);
    }

    fn move_platform(&mut self) {
        self.ride.transform(self.ride.platform).position += far();
    }

    fn mark(&mut self, entity: Entity) {
        self.ride.world.insert_component(entity, PhysicsTeleport);
    }

    fn jump_to_far(&mut self) {
        self.move_platform();
        self.mark(self.ride.platform);
        self.mark(self.rider.entity);
    }

    fn local(&mut self) -> Vect {
        self.ride.transform(self.rider.entity).position
    }

    fn world_pose(&self) -> Transform {
        let body = self.ride.physics.body(self.rider.entity).unwrap();
        let mut pose = Transform::default();
        rapier_math::write_pose(&mut pose, body.position());
        pose
    }

    fn assert_at(&mut self, local: Vect, world: Vect) {
        assert_near(self.local(), local, &self.case);
        assert_near(self.world_pose().position, world, &self.case);
        let body = self.ride.physics.body(self.rider.entity).unwrap();
        assert_near(
            Vect::from_array(body.linvel().to_array()),
            Vect::ZERO,
            &self.case,
        );
    }

    /// The next step with a jump of the script, and then a ride on the platform.
    fn assert_stands_and_rides(&mut self, jump: f32) {
        let before = self.local();
        self.rider.velocity = Vect::Y * jump;
        self.walk();
        assert_near(self.rider.velocity, Vect::Y * jump, &self.case);
        assert_eq!(self.rider.is_on_floor(), jump == 0.0, "{}", self.case);
        if jump == 0.0 {
            assert_near(self.local(), before, &self.case);
            self.ride.end_step();
            self.ride.steps(&mut self.rider, 30, Vect::X * SPEED);
            let slip = (self.local() - before).length();
            assert!(slip < 0.06, "{} slips {slip}", self.case);
        }
    }
}

fn start() -> Vect {
    Vect::X * START + Vect::Y * (1.0 + MARGIN)
}

type Step = fn(&mut Passenger);

/// The orders of the jump and of `moveAndSlide()` before one physics step.
const STEPS: [(&str, Step); 4] = [
    ("no move", Passenger::jump_to_far),
    ("a move before the jump", |passenger| {
        passenger.walk();
        passenger.jump_to_far();
    }),
    ("a move after the jump", |passenger| {
        passenger.jump_to_far();
        passenger.walk();
    }),
    ("a jump in the phase before the move", |passenger| {
        passenger.jump_to_far();
        passenger
            .ride
            .physics
            .prepare_queries(&passenger.ride.world);
        passenger.walk();
    }),
];

#[test]
fn a_character_goes_with_the_platform_that_it_teleports_with() {
    for shape in shapes() {
        for (name, step) in STEPS {
            for jump in [0.0, JUMP] {
                let mut passenger = Passenger::new(&shape, name);
                step(&mut passenger);
                passenger.ride.end_step();
                passenger.assert_at(start(), start() + far());
                passenger.assert_stands_and_rides(jump);
            }
        }
    }
}

#[test]
fn a_new_local_place_counts_below_the_new_place_of_the_platform() {
    for shape in shapes() {
        for walks in [false, true] {
            let mut passenger = Passenger::new(&shape, "an edit of the local place");
            if walks {
                passenger.walk();
            }
            passenger.jump_to_far();
            let rider = passenger.rider.entity;
            passenger.ride.transform(rider).position -= Vect::X * 2.0;
            passenger.ride.end_step();
            let place = start() - Vect::X * 2.0;
            passenger.assert_at(place, place + far());
            passenger.assert_stands_and_rides(0.0);
        }
    }
}

#[test]
fn a_character_goes_with_a_platform_two_levels_above() {
    for shape in shapes() {
        let mut passenger = Passenger::new(&shape, "an entity without a body between");
        let seat = passenger.ride.world.spawn();
        let offset = Vect::X * 0.5 + Vect::Y * 0.25;
        let transform = Transform {
            position: offset,
            ..Default::default()
        };
        passenger.ride.world.insert_component(seat, transform);
        let platform = passenger.ride.platform;
        set_parent(
            &mut passenger.ride.world,
            seat,
            Some(platform),
            KeepTransform::Local,
        )
        .unwrap();
        passenger.set_parent(seat);
        passenger.rest();
        passenger.jump_to_far();
        passenger.ride.end_step();
        passenger.assert_at(start() - offset, start() + far());
        passenger.assert_stands_and_rides(0.0);
    }
}

/// The up direction of a character stays +Y, as below each turned parent.
#[test]
fn a_character_turns_with_the_platform_in_the_teleport() {
    for shape in shapes() {
        let mut passenger = Passenger::new(&shape, "a turn");
        passenger.jump_to_far();
        let platform = passenger.ride.platform;
        passenger.ride.transform(platform).rotation = tilt(TURN);
        passenger.ride.end_step();
        passenger.assert_at(start(), far() + rotate(tilt(TURN), start()));
        let right = rotate(passenger.world_pose().rotation, Vect::X);
        assert_near(right, rotate(tilt(TURN), Vect::X), &passenger.case);
        passenger.walk();
        assert!(passenger.rider.is_on_floor(), "{}", passenger.case);
        assert_near(passenger.rider.velocity, Vect::ZERO, &passenger.case);
    }
}

/// A character does not go with its parent, so a mark on one of the two does not move it.
#[test]
fn a_mark_on_only_one_of_the_two_keeps_the_exact_world_place() {
    type Marked = fn(&Passenger) -> Entity;
    let marks: [(&str, Marked); 2] = [
        ("a mark on the platform", |passenger| {
            passenger.ride.platform
        }),
        ("a mark on the character", |passenger| {
            passenger.rider.entity
        }),
    ];
    for shape in shapes() {
        for (name, marked) in marks {
            for walks in [false, true] {
                let run = |mark: bool| {
                    let mut passenger = Passenger::new(&shape, name);
                    if walks {
                        passenger.walk();
                    }
                    passenger.move_platform();
                    if mark {
                        passenger.mark(marked(&passenger));
                    }
                    passenger.ride.end_step();
                    let local = passenger.local();
                    let pose = passenger.world_pose();
                    (pose.position, pose.rotation, local, passenger.case)
                };
                let (position, rotation, local, case) = run(true);
                assert_near(position, start(), &case);
                let without = run(false);
                assert_eq!(
                    (position, rotation, local),
                    (without.0, without.1, without.2),
                    "{case}"
                );
            }
        }
    }
}

/// A move adds the motion of the platform in the last step, and usually the platform then makes
/// the same motion. In the step of the jump it does not.
#[test]
fn a_character_on_a_moving_platform_keeps_its_place_in_the_jump() {
    for shape in shapes() {
        for speed in [Vect::X * SPEED, Vect::Y * SPEED, Vect::Y * -SPEED] {
            for (name, step) in STEPS {
                let case = format!("{name} after a speed of {speed}");
                let mut passenger = Passenger::new(&shape, &case);
                passenger.ride.steps(&mut passenger.rider, 30, speed);
                let local = passenger.local();
                let platform = passenger.ride.platform;
                let place = passenger.ride.transform(platform).position + local;
                step(&mut passenger);
                passenger.ride.end_step();
                passenger.assert_at(local, place + far());
                passenger.assert_stands_and_rides(0.0);
            }
        }
    }
}

/// A body between the two that stays in the world keeps the character with it.
#[test]
fn a_character_stays_with_a_body_above_it_that_does_not_teleport() {
    type Between = fn(&mut Passenger, Entity);
    let character: Between = |passenger, seat| {
        let world = &mut passenger.ride.world;
        world.insert_component(seat, CharacterBody::default());
    };
    let dynamic: Between = |passenger, seat| {
        let body = Body {
            kind: BodyKind::Dynamic,
            ..Default::default()
        };
        passenger.ride.world.insert_component(seat, body);
    };
    let joined: Between = |passenger, seat| {
        let body = Body {
            kind: BodyKind::Dynamic,
            ..Default::default()
        };
        let joint = Joint {
            enabled: true,
            anchor: Default::default(),
            kind: JointKind::Fixed,
        };
        passenger.ride.world.insert_component(seat, body);
        passenger.ride.world.insert_component(seat, joint);
    };
    for (name, between, goes) in [
        ("a character between", character, false),
        ("a dynamic body between", dynamic, false),
        ("a joined body between", joined, true),
    ] {
        let mut passenger = Passenger::new(&box_shape(0.25, 0.5), name);
        let seat = passenger.ride.world.spawn();
        let platform = passenger.ride.platform;
        let world = &mut passenger.ride.world;
        world.insert_component(seat, Transform::default());
        set_parent(world, seat, Some(platform), KeepTransform::Local).unwrap();
        between(&mut passenger, seat);
        passenger.set_parent(seat);
        passenger.rest();
        passenger.jump_to_far();
        passenger.ride.end_step();
        let place = if goes { start() + far() } else { start() };
        passenger.assert_at(start(), place);
    }
}
