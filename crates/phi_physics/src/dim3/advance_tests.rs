//! Conservative advancement goes on after the cast of parry stops near a face with no hit.

use rapier3d::math::{Pose, Vector};
use rapier3d::parry::shape::{Ball, Capsule, Cuboid, Cylinder, Shape};

use super::near_part::advance;

/// All shapes have this distance from their center to their bottom.
const REACH: f32 = 0.5;

fn shapes() -> [(&'static str, Box<dyn Shape>); 4] {
    [
        ("box", Box::new(Cuboid::new(Vector::new(0.25, REACH, 0.25)))),
        ("capsule", Box::new(Capsule::new_y(0.25, 0.25))),
        ("ball", Box::new(Ball::new(REACH))),
        ("cylinder", Box::new(Cylinder::new(REACH, 0.25))),
    ]
}

/// A part of a box, with its top at 0.5. Each way in these tests ends above this top.
fn part() -> Cuboid {
    Cuboid::new(Vector::new(1.6, 0.5, 1.5))
}

fn directions(down: f32) -> impl Iterator<Item = Vector> {
    let down = down.to_radians();
    (0..12).map(move |index| {
        let turn = index as f32 * 0.53;
        Vector::new(
            turn.cos() * down.cos(),
            -down.sin(),
            turn.sin() * down.cos(),
        )
    })
}

#[test]
fn an_advance_onto_a_face_gives_the_time_and_the_normal_of_the_face() {
    for (name, shape) in shapes() {
        for down in [5.0_f32, 30.0, 45.0, 80.0] {
            for direction in directions(down) {
                for index in 0..20 {
                    let gap = 0.0003 + index as f32 * 0.0037;
                    let way = gap / down.to_radians().sin();
                    let start = Vector::new(0.1, 1.0 + gap, -0.2);
                    let pose = Pose::from_translation(start);
                    let hit = advance(&pose, direction, &part(), shape.as_ref(), way + 0.1);
                    let hit = hit.unwrap();
                    assert!(
                        hit.is_some_and(|hit| (hit.time_of_impact - way).abs() < 1.0e-4
                            && hit.normal1.y > 0.999),
                        "{name} at {down} degrees along {direction} from a gap of {gap}: \
                         the way is {way}, and the hit is {hit:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn an_advance_up_or_along_from_a_very_small_gap_gives_no_hit() {
    for (name, shape) in shapes() {
        let pose = Pose::from_translation(Vector::new(0.1, 1.0 + 5.0e-6, -0.2));
        for direction in directions(0.0).chain([Vector::Y]) {
            let hit = advance(&pose, direction, &part(), shape.as_ref(), 0.4).unwrap();
            assert!(hit.is_none(), "{name} along {direction}: {hit:?}");
        }
    }
}

/// The side of a cylinder is round in the direction of the move, so its hit can be late (see
/// `advance`).
#[test]
fn an_advance_onto_a_side_of_the_part_gives_the_time_and_the_normal_of_the_side() {
    for (name, shape) in shapes() {
        let reach = shape.compute_local_aabb().maxs.x;
        for turn in [-40.0_f32, -10.0, 0.0, 25.0] {
            let turn = turn.to_radians();
            let direction = Vector::new(turn.cos(), 0.0, turn.sin());
            for index in 0..20 {
                let gap = 0.0003 + index as f32 * 0.0137;
                let way = gap / turn.cos();
                let start = Vector::new(-1.6 - reach - gap, 0.1, -0.2);
                let pose = Pose::from_translation(start);
                let hit = advance(&pose, direction, &part(), shape.as_ref(), way + 0.1).unwrap();
                assert!(
                    hit.is_some_and(
                        |hit| (hit.time_of_impact - way).abs() < 1.0e-3 && hit.normal1.x < -0.999
                    ),
                    "{name} along {direction} from a gap of {gap}: the way is {way}, and the hit \
                     is {hit:?}"
                );
            }
        }
    }
}

#[test]
fn an_advance_down_from_a_very_small_gap_hits_at_once() {
    for (name, shape) in shapes() {
        let pose = Pose::from_translation(Vector::new(0.1, 1.0 + 5.0e-6, -0.2));
        for direction in directions(45.0).chain([Vector::NEG_Y]) {
            let hit = advance(&pose, direction, &part(), shape.as_ref(), 0.4).unwrap();
            assert!(
                hit.is_some_and(|hit| hit.time_of_impact == 0.0),
                "{name} along {direction}: {hit:?}"
            );
        }
    }
}
