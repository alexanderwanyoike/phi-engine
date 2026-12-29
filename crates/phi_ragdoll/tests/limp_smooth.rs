//! The picture of a limp part blends its physics poses, from its pose before its first dynamic
//! step (section 7.5 of the ragdolls HLDD).

mod support;

use phi_scene::{InterpolatedPose3D, RenderPose3D};
use support::figure_scene::{ball, model, PARTS, SPINE};
use support::probes::probes;
use support::ragdoll_app::{app, named, start, Script, DT};

const START: u32 = 20;

#[test]
fn a_limp_part_blends_from_its_pose_before_its_first_dynamic_step() {
    let mut script = Script::default();
    script.fixed.insert(START, vec![start()]);
    let mut app = app(vec![model([0.0; 3], 1.0, ball())], script, "Sway", 0.0);
    app.step_frames(START, DT);
    let index = START as usize - 1;
    let before = &probes(&app).after_script[index];
    let after = &probes(&app).after_step[index];
    for bone in PARTS {
        let entity = named(&app.world, bone);
        let history = app.world.get_component::<InterpolatedPose3D>(entity);
        let (before, after) = (before.bones[bone].local, after.bones[bone].local);
        assert_eq!(
            history.map(|history| (
                history.previous_position,
                history.previous_rotation,
                history.current_position,
                history.current_rotation
            )),
            Some((
                before.position,
                before.rotation,
                after.position,
                after.rotation
            )),
            "{bone}"
        );
        assert!(
            app.world.get_component::<RenderPose3D>(entity).is_none(),
            "the clip gives {bone} no picture pose"
        );
    }
    let spine = named(&app.world, SPINE);
    assert!(app.world.get_component::<RenderPose3D>(spine).is_some());
}
