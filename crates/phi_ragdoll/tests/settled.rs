//! A ragdoll tells when it settled: it is limp or powered, and each started part is dynamic in
//! the physics, had one physics step as a dynamic body, and sleeps (HLDD 7.6).

mod support;

use phi_core::{App, World};
use phi_physics::PhysicsWorld3D;
use phi_ragdoll::is_settled;
use support::figure_scene::{ball, floor, hero};
use support::ragdoll_app::{app, hold_clip, named, start, start_powered, stop, Action, Script, DT};

const START: u32 = 20;
/// Long enough for a limp rig to fall and for each part to sleep.
const REST: u32 = 600;

/// The answers of `is_settled` in the script phases, with the name of the phase.
#[derive(Default)]
struct Answers(Vec<(&'static str, bool)>);

fn ask(phase: &'static str) -> Action {
    Box::new(move |world: &mut World| {
        let physics = world.get_resource::<PhysicsWorld3D>().unwrap();
        let settled = is_settled(world, physics, named(world, "Body"));
        world
            .resource_or_default::<Answers>()
            .0
            .push((phase, settled));
    })
}

fn settled(app: &App) -> bool {
    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    is_settled(&app.world, physics, named(&app.world, "Body"))
}

/// The figure with the default damping of a rig. The rig of the other tests has no damping, and
/// its spheres then roll on the floor with no end.
fn figure(script: Script, held: bool) -> App {
    let mut hero = hero([0.0, 1.01, 0.0], 1.0, ball());
    let rig = hero["children"][0]["physics_rig"].as_object_mut().unwrap();
    rig.remove("linear_damping");
    rig.remove("angular_damping");
    let entities = vec![floor(), hero];
    let mut app = app(entities, script, "Walk", 0.1);
    if held {
        hold_clip(&mut app.world, "Walk", 0.1);
    }
    app
}

#[test]
fn a_rig_that_a_trigger_starts_settles_only_after_its_fall() {
    let mut script = Script::default();
    script.fixed.insert(START, vec![ask("before the start")]);
    script
        .physics
        .insert(START, vec![start(), ask("in the phase of the start")]);
    script
        .fixed
        .insert(START + 1, vec![ask("in the next step")]);
    script
        .physics
        .insert(START + 1, vec![ask("after the first dynamic step")]);
    script.fixed.insert(START + 10, vec![ask("in the fall")]);
    // START is before the time that a still body needs to sleep, so this test cannot find a part
    // that sleeps before its first dynamic step. The test of `PhysicsWorld3D::is_settled` guards
    // that.
    let mut app = figure(script, true);
    app.step_frames(START + REST, DT);
    let answers = &app.world.get_resource::<Answers>().unwrap().0;
    assert_eq!(answers.len(), 5);
    for (phase, settled) in answers {
        assert!(!settled, "the rig is settled {phase}");
    }
    assert!(settled(&app), "the limp rig lies still and is not settled");
}

#[test]
fn a_powered_rig_settles_only_with_a_still_clip() {
    for held in [true, false] {
        let mut script = Script::default();
        script.fixed.insert(START, vec![start_powered(1.0)]);
        let mut app = figure(script, held);
        app.step_frames(START + REST, DT);
        assert_eq!(settled(&app), held, "a clip that is held: {held}");
    }
}

#[test]
fn a_rig_that_blends_back_or_is_off_is_not_settled() {
    let mut script = Script::default();
    script.fixed.insert(START, vec![start()]);
    script.fixed.insert(START + REST, vec![stop(1.0)]);
    let mut app = figure(script, false);
    assert!(!settled(&app), "the rig is settled before a start");
    app.step_frames(START + REST - 1, DT);
    assert!(settled(&app), "the limp rig lies still and is not settled");
    app.step_frames(1, DT);
    assert!(!settled(&app), "the rig is settled in its blend");
    app.step_frames(70, DT);
    assert!(!settled(&app), "the rig is settled after its blend");
}
