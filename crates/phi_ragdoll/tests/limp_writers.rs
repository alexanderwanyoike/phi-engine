//! After a start, physics is the one writer of each bone with a part, and the clip of the others.
//! In a blend back, the ragdoll writes the parts before the physics step.

mod support;

use phi_core::Transform3D;
use phi_scene::ClipPose;
use support::figure_scene::{ball, model, PARTS, SPINE};
use support::probes::probes;
use support::ragdoll_app::{app, named, start, stop, Script, DT};

/// The step of the start, in the key span from 0.25 to 0.5 seconds of the clip.
const START: u32 = 20;
const STEPS: u32 = 40;
/// The bones that the clip `Sway` moves.
const SWAYED: [&str; 4] = ["Hips", "Arm", "Leg", SPINE];

fn run(start_at: Option<u32>) -> phi_core::App {
    let mut script = Script::default();
    if let Some(step) = start_at {
        script.fixed.insert(step, vec![start()]);
    }
    let mut app = app(vec![model([0.0; 3], 1.0, ball())], script, "Sway", 0.0);
    app.step_frames(STEPS, DT);
    app
}

#[test]
fn each_bone_has_one_writer_in_each_step() {
    let app = run(Some(START));
    let probes = probes(&app);
    assert_eq!(probes.after_step.len(), STEPS as usize);
    for (index, after_script) in probes.after_script.iter().enumerate() {
        let step = index as u32 + 1;
        for (bone, before_clip) in &after_script.bones {
            let after_clip = probes.after_clip[index].bones[bone];
            let after_step = probes.after_step[index].bones[bone];
            if let Some(last) = index.checked_sub(1) {
                let last_step = probes.after_step[last].bones[bone];
                assert_eq!(
                    before_clip.local, last_step.local,
                    "step {step}: {bone} has a writer between the steps"
                );
            }
            let clip_wrote = after_clip.local != before_clip.local;
            let physics_wrote = after_step.local != after_clip.local;
            let limp = PARTS.contains(&bone.as_str()) && step >= START;
            let swayed = SWAYED.contains(&bone.as_str());
            assert_eq!(
                (clip_wrote, physics_wrote),
                (swayed && !limp, limp),
                "step {step}: the writers of {bone}"
            );
        }
    }
}

#[test]
fn the_clip_pose_of_a_limp_part_follows_the_clip() {
    let limp = run(Some(START));
    let plain = run(None);
    for bone in PARTS {
        let clip = limp
            .world
            .get_component::<ClipPose>(named(&limp.world, bone))
            .copied();
        let pose = plain
            .world
            .get_component::<Transform3D>(named(&plain.world, bone))
            .copied();
        assert_eq!(clip.map(|clip| clip.0), pose, "{bone}");
    }
}

#[test]
fn a_part_that_blends_has_the_ragdoll_as_its_one_writer() {
    const STOP: u32 = 30;
    // The blend of 0.1 seconds ends in the 6th step.
    const END: u32 = STOP + 5;
    let mut script = Script::default();
    script.fixed.insert(START, vec![start()]);
    script.fixed.insert(STOP, vec![stop(0.1)]);
    let mut app = app(vec![model([0.0; 3], 1.0, ball())], script, "Sway", 0.0);
    app.step_frames(STEPS, DT);
    let probes = probes(&app);
    for step in STOP..=END {
        let index = step as usize - 1;
        for part in PARTS {
            let before = probes.after_script[index].bones[part].local;
            let blended = probes.after_clip[index].bones[part].local;
            let stepped = probes.after_step[index].bones[part].local;
            assert_ne!(
                blended, before,
                "step {step}: the blend does not write {part}"
            );
            assert_eq!(stepped, blended, "step {step}: physics writes {part}");
        }
    }
    for part in PARTS {
        let entity = named(&app.world, part);
        assert!(
            app.world.get_component::<ClipPose>(entity).is_none(),
            "{part}"
        );
    }
}
