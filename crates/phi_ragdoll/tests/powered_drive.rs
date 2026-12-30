//! A powered part gets a drive toward its clip pose in each fixed step.

mod support;

use phi_core::{App, World};
use phi_scene::{drive_pose, ClipPose, HangingPart, JointDrive3D, PoseOffset};
use support::figure_scene::{ball, floor, hero, PARTS};
use support::ragdoll_app::{app, named, start, start_powered, Action, Script, DT};

const START: u32 = 20;

fn run(fixed: Vec<(u32, Action)>, steps: u32) -> App {
    let mut script = Script::default();
    for (step, action) in fixed {
        script.fixed.entry(step).or_default().push(action);
    }
    let entities = vec![floor(), hero([0.0, 1.01, 0.0], 1.0, ball())];
    let mut app = app(entities, script, "Walk", 0.0);
    app.step_frames(steps, DT);
    app
}

fn drive(world: &World, bone: &str) -> Option<JointDrive3D> {
    world
        .get_component::<JointDrive3D>(named(world, bone))
        .copied()
}

/// The pose of the clip of this step, in the space of the drive.
fn clip(world: &World, bone: &str) -> (phi_core::Vec3, phi_core::Quat) {
    let part = named(world, bone);
    let ClipPose(clip) = *world.get_component::<ClipPose>(part).unwrap();
    drive_pose(world, part, &clip).unwrap()
}

#[test]
fn a_powered_part_drives_toward_its_clip_pose_at_a_frequency_from_its_strength() {
    for (strength, frequency) in [(1.0, 4.0), (0.25, 2.0)] {
        let app = run(vec![(START, start_powered(strength))], START + 10);
        for bone in PARTS {
            let (position, rotation) = clip(&app.world, bone);
            assert_eq!(
                drive(&app.world, bone),
                Some(JointDrive3D {
                    position,
                    rotation,
                    frequency,
                    holds_weight: app
                        .world
                        .get_component::<HangingPart>(named(&app.world, bone))
                        .is_none(),
                }),
                "{bone}"
            );
        }
    }
}

#[test]
fn a_limp_part_has_no_drive() {
    let app = run(vec![(START, start())], START + 10);
    let again = run(
        vec![(START, start_powered(1.0)), (START + 5, start())],
        START + 10,
    );
    for bone in PARTS {
        assert_eq!(drive(&app.world, bone), None, "{bone}");
        assert_eq!(drive(&again.world, bone), None, "{bone}");
    }
}

#[test]
fn the_difference_of_a_limp_part_to_its_clip_fades_to_the_bits_of_the_clip() {
    let powered = START + 30;
    let fade = (PoseOffset::FADE / DT).ceil() as u32 + 1;
    let first = run(
        vec![(START, start()), (powered, start_powered(1.0))],
        powered,
    );
    let arm = clip(&first.world, "Arm");
    let driven = drive(&first.world, "Arm").unwrap();
    assert!(
        driven.rotation.angle_between(arm.1) > 0.05,
        "the arm drives to its clip at once"
    );
    let faded = run(
        vec![(START, start()), (powered, start_powered(1.0))],
        powered + fade,
    );
    for bone in PARTS {
        let (position, rotation) = clip(&faded.world, bone);
        let found = drive(&faded.world, bone).unwrap();
        assert_eq!(
            (found.position, found.rotation),
            (position, rotation),
            "{bone}"
        );
    }
}

#[test]
fn a_powered_part_with_no_pose_for_its_drive_has_no_drive() {
    let mut app = run(vec![(START, start_powered(1.0))], START + 5);
    let arm = named(&app.world, "Arm");
    app.world.remove_component::<ClipPose>(arm);
    app.step_frames(1, DT);
    assert_eq!(drive(&app.world, "Arm"), None);
}
