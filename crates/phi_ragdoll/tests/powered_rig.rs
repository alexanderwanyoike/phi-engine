//! A powered rig follows its clip, shows a hit and stays on its feet.

mod support;

use phi_core::{App, Vec3};
use phi_physics::PhysicsWorld3D;
use phi_scene::{Body, BodyKind, JointDrive3D, PoseOffset};
use support::figure_scene::{ball, floor, hero, PARTS};
use support::probes::{probes, Snapshot};
use support::ragdoll_app::{
    app, hit, hold_clip, named, start, start_powered, start_powered_from, stop, Action, Script, DT,
};

const START: u32 = 20;
const WALK: Vec3 = Vec3::new(0.0, 0.0, 1.5);

/// A change of the table, its actions, and the last step of the check.
type Row = (&'static str, Vec<(u32, Action)>, u32);

struct Run {
    velocity: Vec3,
    clip: &'static str,
    held: bool,
    chest: serde_json::Value,
}

impl Default for Run {
    fn default() -> Self {
        Self {
            velocity: Vec3::ZERO,
            clip: "Walk",
            held: false,
            chest: ball(),
        }
    }
}

impl Run {
    fn run(&self, fixed: Vec<(u32, Action)>, steps: u32) -> App {
        let mut script = Script::walking(self.velocity);
        for (step, action) in fixed {
            script.fixed.entry(step).or_default().push(action);
        }
        let entities = vec![floor(), hero([0.0, 1.01, 0.0], 1.0, self.chest.clone())];
        let mut app = app(entities, script, self.clip, 0.1);
        if self.held {
            hold_clip(&mut app.world, self.clip, 0.1);
        }
        app.step_frames(steps, DT);
        app
    }
}

fn after(app: &App, step: u32) -> &Snapshot {
    &probes(app).after_step[step as usize - 1]
}

/// The largest turn of a part from its pose in the run with no ragdoll, in the steps `steps`.
fn largest_turn(app: &App, plain: &App, bone: &str, steps: std::ops::RangeInclusive<u32>) -> f32 {
    steps
        .map(|step| {
            let (found, clip) = (after(app, step).bones[bone], after(plain, step).bones[bone]);
            found.world.rotation.angle_between(clip.world.rotation)
        })
        .fold(0.0, f32::max)
}

/// The largest move of any part in one step, in the steps `steps`.
fn largest_step(app: &App, steps: std::ops::RangeInclusive<u32>) -> f32 {
    steps
        .flat_map(|step| {
            PARTS.map(|bone| {
                let (before, now) = (after(app, step - 1), after(app, step));
                before.bones[bone]
                    .world
                    .position
                    .distance(now.bones[bone].world.position)
            })
        })
        .fold(0.0, f32::max)
}

fn is_sleeping(app: &App, bone: &str) -> bool {
    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    physics.body(named(&app.world, bone)).unwrap().is_sleeping()
}

#[test]
fn a_hit_turns_the_struck_arm_most_and_the_model_stays_on_its_feet() {
    let (hit_step, end) = (START + 30, START + 30 + 90);
    let setup = Run::default();
    let powered = || -> Vec<(u32, Action)> { vec![(START, start_powered(1.0))] };
    let mut actions = powered();
    actions.push((hit_step, hit("Arm", Vec3::new(0.0, 0.0, 2.0))));
    let app = setup.run(actions, end);
    let unhit = setup.run(powered(), end);
    let turn = |bone| largest_turn(&app, &unhit, bone, hit_step..=hit_step + 30);
    let (arm, chest, hips) = (turn("Arm"), turn("Chest"), turn("Hips"));
    assert!(arm > 0.1, "the hit turns the arm {arm} rad");
    assert!(
        chest > 0.01 && chest < arm / 2.0,
        "the chest turns {chest} rad"
    );
    assert!(hips < chest, "the hips turn {hips} rad");
    let plain = setup.run(Vec::new(), end);
    for step in hit_step..=end {
        let height = after(&app, step).bones["Hips"].world.position.y;
        let held = after(&plain, step).bones["Hips"].world.position.y;
        assert!(
            (height - held).abs() < 0.03,
            "step {step}: the hips are at {height} m"
        );
    }
    for bone in PARTS {
        let back = largest_turn(&app, &unhit, bone, end - 10..=end);
        assert!(
            back < 0.06,
            "{bone} is {back} rad from its pose with no hit at the end"
        );
    }
}

#[test]
fn a_powered_walk_with_a_clip_outside_the_limits_stays_on_the_clip() {
    let end = START + 120;
    let walk = |swing: u32| {
        let setup = Run {
            velocity: WALK,
            clip: "Sway",
            chest: serde_json::json!({ "kind": "ball", "swing_degrees": swing }),
            ..Run::default()
        };
        setup.run(vec![(START, start_powered(1.0))], end)
    };
    let (tight, wide) = (walk(5), walk(90));
    let chest_in_hips = |app: &App, step| {
        let bones = &after(app, step).bones;
        let (hips, chest) = (bones["Hips"].world.rotation, bones["Chest"].world.rotation);
        hips.angle_between(chest)
    };
    let swing = (START + 30..=end)
        .map(|step| chest_in_hips(&tight, step))
        .fold(0.0, f32::max);
    assert!(
        swing > 10_f32.to_radians(),
        "the chest swings only {swing} rad in the hips"
    );
    for bone in PARTS {
        let turn = largest_turn(&tight, &wide, bone, START..=end);
        assert!(
            turn < 0.08,
            "the limit turns {bone} {turn} rad away from the walk"
        );
    }
}

#[test]
fn no_change_between_limp_and_powered_makes_a_part_snap() {
    let setup = Run::default();
    // The limp rig lies still on the floor at the change.
    let change = START + 90;
    let end = change + 30;
    let plain = setup.run(Vec::new(), end);
    let walk = largest_step(&plain, change..=end);
    let fade_steps = PoseOffset::FADE / DT;
    let rows: Vec<Row> = vec![
        ("off to powered", vec![(change, start_powered(1.0))], end),
        (
            "powered to limp",
            vec![(START, start_powered(1.0)), (change, start())],
            // A free fall after that is no snap.
            change + 3,
        ),
        (
            "limp to powered",
            vec![(START, start()), (change, start_powered(1.0))],
            end,
        ),
        (
            "blending to powered",
            vec![
                (START, start()),
                (change - 5, stop(0.5)),
                (change, start_powered(1.0)),
            ],
            end,
        ),
        (
            "powered to powered",
            vec![(START, start_powered(1.0)), (change, start_powered(0.25))],
            end,
        ),
    ];
    for (row, actions, last) in rows {
        let app = setup.run(actions, end);
        let before = after(&app, change - 1);
        let way = PARTS
            .map(|bone| {
                let clip = after(&plain, change - 1).bones[bone].world.position;
                before.bones[bone].world.position.distance(clip)
            })
            .into_iter()
            .fold(0.0, f32::max);
        let limit = walk + 2.0 * way / fade_steps + 0.01;
        // Only the steps of the fade belong to the change. Later, a corner of the linear keys
        // of the walk moves a leg by its turn speed in one step, also with no change.
        let found = largest_step(&app, change..=last.min(change + fade_steps as u32));
        assert!(
            found < limit,
            "{row}: a part moves {found} m in one step, more than {limit} m"
        );
    }
}

#[test]
fn a_powered_rig_with_a_clip_at_speed_0_sleeps_with_the_same_drive_bits() {
    let setup = Run {
        held: true,
        ..Run::default()
    };
    let mut app = setup.run(vec![(START, start_powered(1.0))], START + 400);
    let drives = |app: &App| {
        PARTS.map(|bone| {
            *app.world
                .get_component::<JointDrive3D>(named(&app.world, bone))
                .unwrap()
        })
    };
    let first = drives(&app);
    app.step_frames(1, DT);
    let bits = |drive: &JointDrive3D| {
        (
            drive.position.to_array().map(f32::to_bits),
            drive.rotation.to_array().map(f32::to_bits),
        )
    };
    for (old, new) in first.iter().zip(drives(&app).iter()) {
        assert_eq!(bits(old), bits(new));
    }
    for bone in PARTS {
        assert!(is_sleeping(&app, bone), "{bone} is awake");
    }
}

#[test]
fn a_powered_rig_that_a_walk_carries_stays_awake_and_on_its_clip() {
    for from in [None, Some("Chest")] {
        let setup = Run {
            held: true,
            velocity: WALK,
            ..Run::default()
        };
        let starts = match from {
            Some(bone) => start_powered_from(bone, 1.0),
            None => start_powered(1.0),
        };
        let end = START + 400;
        let app = setup.run(vec![(START, starts)], end);
        let plain = setup.run(Vec::new(), end);
        let hips = app.world.get_component::<Body>(named(&app.world, "Hips"));
        let hips_kind = hips.map(|body| body.kind);
        let wanted = if from.is_some() {
            BodyKind::Kinematic
        } else {
            BodyKind::Dynamic
        };
        assert_eq!(hips_kind, Some(wanted), "{from:?}");
        for bone in PARTS {
            let is_started = from.is_none() || matches!(bone, "Chest" | "Arm");
            assert!(
                !(is_started && is_sleeping(&app, bone)),
                "{from:?}: {bone} sleeps"
            );
            let gap = after(&app, end).bones[bone]
                .world
                .position
                .distance(after(&plain, end).bones[bone].world.position);
            // One step of the walk is 25 mm, so the hips do not lag a step behind.
            let limit = if bone == "Hips" { 0.01 } else { 0.03 };
            assert!(gap < limit, "{from:?}: {bone} is {gap} m from its clip");
        }
    }
}

#[test]
fn an_arm_that_five_hits_bend_comes_back_to_its_clip() {
    let setup = Run::default();
    let first = START + 20;
    let powered = || -> Vec<(u32, Action)> { vec![(START, start()), (first, start_powered(1.0))] };
    let mut actions = powered();
    for hit_number in 0..5 {
        let step = first + 3 + hit_number * 4;
        actions.push((step, start_powered(1.0)));
        actions.push((step, hit("Arm", Vec3::new(0.0, 0.0, 1.5))));
    }
    let end = first + 3 + 16 + 90;
    let app = setup.run(actions, end);
    let unhit = setup.run(powered(), end);
    let bent = largest_turn(&app, &unhit, "Arm", first + 3..=first + 25);
    assert!(bent > 0.15, "the hits bend the arm only {bent} rad");
    let back = largest_turn(&app, &unhit, "Arm", end - 10..=end);
    assert!(
        back < 0.06,
        "the arm is {back} rad from its pose with no hit"
    );
}

#[test]
fn a_rig_at_the_smallest_strengths_keeps_finite_poses() {
    let end = START + 60;
    for strength in [f32::MIN_POSITIVE, f32::from_bits(1)] {
        let app = Run::default().run(vec![(START, start_powered(strength))], end);
        for step in START..=end {
            for bone in PARTS {
                let pose = after(&app, step).bones[bone].world;
                assert!(
                    pose.position.is_finite() && pose.rotation.is_finite(),
                    "{strength}: {bone} is not finite after step {step}"
                );
            }
        }
    }
}
