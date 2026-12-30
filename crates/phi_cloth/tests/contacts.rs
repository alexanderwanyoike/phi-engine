//! The tails of the test model in contact with the torso and with each other, in the second run of
//! section 11 of the cloth design: still, a run, a turn, a jump, a landing, then still.

mod support;

use std::time::Instant;

use phi_core::{App, Quat, Stage, Transform3D, Vec3, World};
use phi_physics::PhysicsSettings;
use phi_ragdoll::RagdollPlugin;
use phi_scene::{world_transform_3d, ClothBody, ClothBodyPiece};
use serde_json::{json, Value};

use support::cloth_app::{app_of, body, named, DT};
use support::cloth_character::{TAIL_COLUMNS, TAIL_ROWS};

const TORSO_RADIUS: f32 = 0.13;
const TORSO_HALF_HEIGHT: f32 = 0.2;
/// Half of the shortest rest edge, the rule of the Rapier cloth.
const PARTICLE_RADIUS: f32 = 0.0125;
/// The deepest that a particle centre can go into the torso, about half of the particle radius.
const MAX_DEPTH: f32 = 0.006;

const RUN_START: f32 = 2.0;
const RUN_SPEED: f32 = 6.0;
const RUN_RAMP: f32 = 0.25;
const RUN_TIME: f32 = 1.0;
const TURN_START: f32 = 3.5;
const TURN_TIME: f32 = 0.5;
const TURN_DEGREES: f32 = 160.0;
const JUMP_START: f32 = 4.5;
const JUMP_SPEED: f32 = 5.0;
/// The time after the landing in which the tails must go to sleep, and some more.
const END: f32 = 11.0;

/// The form of a run.
#[derive(Clone, Copy)]
struct Motion {
    /// The capsule of the torso is this far above the torso bone.
    lift: f32,
    turn: bool,
    end: f32,
}

/// The torso is above the tips of the tails, so the tips swing free below it. The limits of the
/// swings are for the free swing of a tail, and not for the shape of this test model.
const FREE_SWING: Motion = Motion {
    lift: 0.2,
    turn: true,
    end: JUMP_START + 2.0,
};

/// Rapier gives a still kinematic body with a turned pose the velocity of the rounding errors of
/// `RigidBodyPosition::interpolate_velocity`, so a turned torso never sleeps and keeps the tails
/// awake. This run has no turn.
const SLEEP: Motion = Motion {
    turn: false,
    end: END,
    ..FREE_SWING
};

/// The torso in its place on the torso bone, in front of all of each tail. After the stop the tails
/// press against it, which is the hardest case for the contact.
const PRESS: Motion = Motion {
    lift: 0.0,
    turn: false,
    end: TURN_START,
};

/// The model runs along +Z, away from its tails, so the tails trail.
fn run_distance(t: f32) -> f32 {
    let acceleration = RUN_SPEED / RUN_RAMP;
    let t = (t - RUN_START).clamp(0.0, RUN_TIME);
    let full = RUN_SPEED * (RUN_TIME - RUN_RAMP);
    if t < RUN_RAMP {
        0.5 * acceleration * t * t
    } else if t < RUN_TIME - RUN_RAMP {
        0.5 * RUN_SPEED * RUN_RAMP + RUN_SPEED * (t - RUN_RAMP)
    } else {
        let left = RUN_TIME - t;
        full - 0.5 * acceleration * left * left
    }
}

fn jump_time(gravity: f32) -> f32 {
    2.0 * JUMP_SPEED / gravity
}

fn jump_height(t: f32, gravity: f32) -> f32 {
    let t = t - JUMP_START;
    if t <= 0.0 || t >= jump_time(gravity) {
        return 0.0;
    }
    JUMP_SPEED * t - 0.5 * gravity * t * t
}

fn turn_angle(t: f32, motion: Motion) -> f32 {
    if !motion.turn {
        return 0.0;
    }
    let part = ((t - TURN_START) / TURN_TIME).clamp(0.0, 1.0);
    (TURN_DEGREES * part).to_radians()
}

/// The fixed steps that ran.
#[derive(Default)]
struct Steps(u32);

/// Puts the model at its place at the end of the coming step.
fn move_model(world: &mut World) {
    let steps = world.resource_or_default::<Steps>().0 + 1;
    world.insert_resource(Steps(steps));
    let t = steps as f32 * DT;
    let gravity = -world.resource_or_default::<PhysicsSettings>().gravity.y;
    let motion = *world.get_resource::<Motion>().unwrap();
    let model = named(world, "Body");
    let transform = Transform3D {
        position: Vec3::new(0.0, jump_height(t, gravity), run_distance(t)),
        rotation: Quat::from_rotation_y(turn_angle(t, motion)),
        scale: Vec3::ONE,
    };
    world.insert_component(model, transform);
}

/// The rig with the torso as a part and the tails with the mask `tail_mask`.
fn rig(tail_mask: &[&str], lift: f32) -> Value {
    let mut node = body();
    let rig = &mut node["physics_rig"];
    rig["layers"] = json!(["parts"]);
    rig["mask"] = json!(["world", "cloth"]);
    let height = 2.0 * (TORSO_HALF_HEIGHT + TORSO_RADIUS);
    let shape = json!({ "capsule": { "radius": TORSO_RADIUS, "height": height } });
    let offset = [0.0, lift, 0.0];
    rig["parts"] = json!([{ "bone": "Torso", "shape": shape, "mass": 8, "offset": offset }]);
    for piece in rig["cloth"].as_array_mut().unwrap() {
        piece["layers"] = json!(["cloth"]);
        piece["mask"] = json!(tail_mask);
    }
    node
}

fn run_app(tail_mask: &[&str], motion: Motion) -> App {
    let mut app = app_of(
        rig(tail_mask, motion.lift),
        "idle",
        |app| {
            app.add_plugin(RagdollPlugin);
            app.add_system(Stage::FixedUpdate, move_model);
        },
        |_| {},
    );
    app.world.insert_resource(Steps(0));
    app.world.insert_resource(motion);
    app
}

/// The numbers of the table of the second run, over the phases of the run.
#[derive(Debug, Default)]
struct Run {
    trail: f32,
    swing_after_stop: f32,
    swing_past_turn: f32,
    tail_stretch: f32,
    edge_stretch: f32,
    gap_before_jump: f32,
    gap_in_jump: f32,
    depth_before_jump: f32,
    depth_in_jump: f32,
    /// A step in the motion before the jump left all particles where they were. Rapier stops a soft
    /// body with a value that is not finite, and its entry then keeps the last good positions.
    stopped: bool,
    /// The time from the landing until no particle moves again.
    sleep_after_landing: Option<f32>,
}

/// The pairs of particles of each edge of the Rapier cloth: along the rows and the columns, both
/// diagonals, and the bend edges over two cells.
fn edges() -> Vec<(usize, usize)> {
    let index = |row: usize, column: usize| row * TAIL_COLUMNS + column;
    let mut edges = Vec::new();
    for row in 0..TAIL_ROWS {
        for column in 0..TAIL_COLUMNS {
            let here = index(row, column);
            if column + 1 < TAIL_COLUMNS {
                edges.push((here, index(row, column + 1)));
            }
            if row + 1 < TAIL_ROWS {
                edges.push((here, index(row + 1, column)));
                if column + 1 < TAIL_COLUMNS {
                    edges.push((here, index(row + 1, column + 1)));
                    edges.push((index(row, column + 1), index(row + 1, column)));
                }
            }
            if column + 2 < TAIL_COLUMNS {
                edges.push((here, index(row, column + 2)));
            }
            if row + 2 < TAIL_ROWS {
                edges.push((here, index(row + 2, column)));
            }
        }
    }
    edges
}

fn stretch(positions: &[Vec3], rest: &[Vec3], (a, b): (usize, usize)) -> f32 {
    positions[a].distance(positions[b]) / rest[a].distance(rest[b])
}

/// The depth of the particle centre inside the torso capsule, below 0 outside.
fn depth_in_torso(world: &World, place: Vec3, lift: f32) -> f32 {
    let torso = world_transform_3d(world, named(world, "Torso")).unwrap().0;
    let local = torso.inverse().transform_point3(place) - Vec3::Y * lift;
    let along = local.y.clamp(-TORSO_HALF_HEIGHT, TORSO_HALF_HEIGHT);
    TORSO_RADIUS - local.distance(Vec3::Y * along)
}

fn tip_in_anchor(piece: &ClothBodyPiece, place: Vec3) -> Vec3 {
    let anchor = piece.anchor_at_step_end.unwrap().0;
    anchor.inverse().transform_point3(place)
}

fn smallest_gap(first: &[Vec3], second: &[Vec3]) -> f32 {
    first
        .iter()
        .flat_map(|a| second.iter().map(move |b| a.distance(*b)))
        .fold(f32::MAX, f32::min)
}

fn second_run(tail_mask: &[&str], motion: Motion) -> Run {
    let mut app = run_app(tail_mask, motion);
    let gravity = -app.world.resource_or_default::<PhysicsSettings>().gravity.y;
    let landing = JUMP_START + jump_time(gravity);
    let tip = (TAIL_ROWS - 1) * TAIL_COLUMNS + TAIL_COLUMNS / 2;
    let middle: Vec<(usize, usize)> = (1..TAIL_ROWS)
        .map(|row| {
            let column = TAIL_COLUMNS / 2;
            (
                (row - 1) * TAIL_COLUMNS + column,
                row * TAIL_COLUMNS + column,
            )
        })
        .collect();
    let edges = edges();
    let mut run = Run {
        gap_before_jump: f32::MAX,
        gap_in_jump: f32::MAX,
        depth_before_jump: f32::MIN,
        depth_in_jump: f32::MIN,
        ..Run::default()
    };
    let mut rest_tips = Vec::new();
    let mut last: Option<Vec<Vec<Vec3>>> = None;
    let mut still_since: Option<f32> = None;
    let steps = (motion.end / DT).round() as u32;
    for step in 1..=steps {
        app.step_frames(1, DT);
        let t = step as f32 * DT;
        let world = &app.world;
        let body = world
            .get_component::<ClothBody>(named(world, "Body"))
            .unwrap();
        let positions: Vec<Vec<Vec3>> = body.pieces.iter().map(|p| p.positions.clone()).collect();
        if step == 1 {
            // The model has not moved yet, so the rest shape is at the anchor of this step.
            rest_tips = body
                .pieces
                .iter()
                .map(|piece| tip_in_anchor(piece, piece.rest_positions[tip]))
                .collect();
        }
        for (piece, rest_place) in body.pieces.iter().zip(&rest_tips) {
            let tip_place = tip_in_anchor(piece, piece.positions[tip]);
            let offset = tip_place - *rest_place;
            if t > RUN_START && t <= RUN_START + RUN_TIME {
                run.trail = run.trail.max(-offset.z);
            }
            if t > RUN_START + RUN_TIME && t <= TURN_START {
                run.swing_after_stop = run.swing_after_stop.max(offset.z);
            }
            if t > TURN_START + TURN_TIME && t <= TURN_START + 2.0 * TURN_TIME {
                // The model turns from +Z toward +X, so in the space of the anchor the tips lag to
                // +X and swing past to -X.
                run.swing_past_turn = run.swing_past_turn.max(-offset.x);
            }
            let rest = &piece.rest_positions;
            let length: f32 = middle
                .iter()
                .map(|&(a, b)| piece.positions[a].distance(piece.positions[b]))
                .sum();
            let rest_length: f32 = middle.iter().map(|&(a, b)| rest[a].distance(rest[b])).sum();
            run.tail_stretch = run.tail_stretch.max(length / rest_length);
            for &edge in &edges {
                run.edge_stretch = run.edge_stretch.max(stretch(&piece.positions, rest, edge));
            }
            let depth = piece
                .positions
                .iter()
                .map(|&place| depth_in_torso(world, place, motion.lift))
                .fold(f32::MIN, f32::max);
            if t < JUMP_START {
                run.depth_before_jump = run.depth_before_jump.max(depth);
            } else if t < landing + 1.0 {
                run.depth_in_jump = run.depth_in_jump.max(depth);
            }
        }
        if t > RUN_START && t < JUMP_START {
            run.stopped |= last.as_ref() == Some(&positions);
        }
        let gap = smallest_gap(&positions[0], &positions[1]);
        if t < JUMP_START {
            run.gap_before_jump = run.gap_before_jump.min(gap);
        } else if t < landing + 1.0 {
            run.gap_in_jump = run.gap_in_jump.min(gap);
        }
        if t > landing {
            if last.as_ref() == Some(&positions) {
                still_since.get_or_insert(t);
            } else {
                still_since = None;
            }
        }
        last = Some(positions);
    }
    run.sleep_after_landing = still_since.map(|since| since - landing);
    run
}

#[test]
fn in_the_second_run_the_tails_trail_swing_and_do_not_go_through_the_torso_or_each_other() {
    let run = second_run(&["parts", "cloth"], FREE_SWING);
    assert!(!run.stopped, "{run:#?}");
    assert!(run.trail >= 0.5, "{run:#?}");
    assert!(run.swing_after_stop >= 0.15, "{run:#?}");
    assert!(run.swing_past_turn >= 0.08, "{run:#?}");
    assert!(run.tail_stretch < 1.25, "{run:#?}");
    assert!(run.edge_stretch < 1.6, "{run:#?}");
    assert!(run.gap_before_jump > PARTICLE_RADIUS, "{run:#?}");
    assert!(run.gap_in_jump > PARTICLE_RADIUS, "{run:#?}");
    assert!(run.depth_before_jump < MAX_DEPTH, "{run:#?}");
    assert!(run.depth_in_jump < MAX_DEPTH, "{run:#?}");
}

#[test]
fn after_the_landing_the_tails_sleep_in_less_than_four_seconds() {
    let run = second_run(&["parts", "cloth"], SLEEP);
    assert!(!run.stopped, "{run:#?}");
    assert!(
        run.sleep_after_landing.is_some_and(|time| time < 4.0),
        "{run:#?}"
    );
}

#[test]
fn tails_that_press_against_the_torso_after_the_stop_do_not_go_into_it() {
    let run = second_run(&["parts", "cloth"], PRESS);
    assert!(!run.stopped, "{run:#?}");
    assert!(run.depth_before_jump < MAX_DEPTH, "{run:#?}");
}

#[test]
fn with_the_cheaper_mask_the_tails_touch_the_torso_and_not_each_other() {
    let run = second_run(&["parts"], FREE_SWING);
    assert!(run.gap_before_jump < PARTICLE_RADIUS, "{run:#?}");
    assert!(run.depth_before_jump < MAX_DEPTH, "{run:#?}");
    assert!(run.depth_in_jump < MAX_DEPTH, "{run:#?}");
}

/// The time of each fixed step for the four cases of contacts of section 11: in the run and the
/// turn, and in the last 3 seconds of the run with no turn, at rest. It asserts nothing. Run it with
/// `--ignored --nocapture` in a build with optimized dependencies.
#[test]
#[ignore = "a measurement"]
fn step_times() {
    let cases: [(&str, &[&str]); 4] = [
        ("tails touch, torso touches", &["parts", "cloth"]),
        ("tails do not touch, torso touches", &["parts"]),
        ("tails touch, no torso", &["cloth"]),
        ("no contacts", &[]),
    ];
    for (case, mask) in cases {
        let moving = step_times_of(mask, FREE_SWING, RUN_START, JUMP_START);
        let turned_at_rest = step_times_of(
            mask,
            Motion {
                end: END,
                ..FREE_SWING
            },
            END - 3.0,
            END,
        );
        let at_rest = step_times_of(mask, SLEEP, END - 3.0, END);
        println!(
            "{case}: run and turn {moving}; at rest after a turn {turned_at_rest}; at rest {at_rest}"
        );
    }
}

/// The 10th, the 50th and the 90th percentile of the step time from `from` to `to`, in ms.
fn step_times_of(mask: &[&str], motion: Motion, from: f32, to: f32) -> String {
    let mut app = run_app(mask, motion);
    let mut times = Vec::new();
    for step in 1..=(motion.end / DT).round() as u32 {
        let start = Instant::now();
        app.step_frames(1, DT);
        let time = start.elapsed().as_secs_f64() * 1000.0;
        let t = step as f32 * DT;
        if t > from && t <= to {
            times.push(time);
        }
    }
    times.sort_by(f64::total_cmp);
    let at = |part: f64| times[((times.len() - 1) as f64 * part) as usize];
    format!("{:.2} / {:.2} / {:.2} ms", at(0.1), at(0.5), at(0.9))
}
