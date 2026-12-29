//! A stop blends a limp ragdoll back to its clip, with no jump of a bone.

mod support;

use phi_core::{App, Mat4, Quat, Transform3D, Vec3, World};
use phi_physics::PhysicsWorld3D;
use phi_scene::{BlendBack, Body, BodyKind, ClipPose, InterpolatedPose3D};
use serde_json::json;
use support::figure_scene::{ball, floor, hero, PARTS};
use support::probes::{drawn, probes, Snapshot};
use support::ragdoll_app::{app, command, named, start, stop, Action, Script, DT};

const START: u32 = 20;
/// One second after the start, the rig lies on the floor.
const STOP: u32 = START + 60;
const BLEND: f32 = 0.5;
const BLEND_STEPS: u32 = 30;
const STEPS: u32 = STOP + BLEND_STEPS + 10;
const JUMP: f32 = 5.0;

fn run(script: Script, steps: u32) -> App {
    let entities = vec![floor(), hero([0.0, 1.01, 0.0], 1.0, ball())];
    let mut app = app(entities, script, "Walk", 0.0);
    app.step_frames(steps, DT);
    app
}

/// Starts at `START`, and runs `actions` in `onFixedUpdate()` of `STOP`.
fn fall_then(actions: Vec<Action>, steps: u32) -> App {
    let mut script = Script::default();
    script.fixed.insert(START, vec![start()]);
    script.fixed.insert(STOP, actions);
    run(script, steps)
}

/// An edit of the world in `onFixedUpdate()` of `STOP`.
type Edit = fn(&mut World);

/// Starts at `START`, and runs `edits` in `onFixedUpdate()` of `STOP`.
fn fall_then_edits(edits: impl IntoIterator<Item = Edit>, steps: u32) -> App {
    let actions = edits
        .into_iter()
        .map(|edit| Box::new(edit) as Action)
        .collect();
    fall_then(actions, steps)
}

fn stops(world: &mut World) {
    support::ragdoll_app::stop_ragdoll(world, BLEND);
}

fn stops_now(world: &mut World) {
    support::ragdoll_app::stop_ragdoll(world, 0.0);
}

fn stops_shorter(world: &mut World) {
    support::ragdoll_app::stop_ragdoll(world, BLEND / 2.0);
}

/// The snapshot after the physics step with the number `step`.
fn after(app: &App, step: u32) -> &Snapshot {
    &probes(app).after_step[step as usize - 1]
}

/// The root node of the model. It goes with the character, and not with the ragdoll.
const ROOT: &str = "Figure";

/// The largest distance that a bone goes in the world from step `step - 1` to step `step`.
fn largest_move(app: &App, step: u32) -> f32 {
    let (before, now) = (after(app, step - 1), after(app, step));
    before
        .bones
        .iter()
        .filter(|(bone, _)| bone.as_str() != ROOT)
        .map(|(bone, pose)| pose.world.position.distance(now.bones[bone].world.position))
        .fold(0.0, f32::max)
}

/// The blend moves each bone from where it lies to its clip in `BLEND_STEPS` steps. A bone may go
/// two times as fast as a straight move at a constant speed, and the clip moves it too.
fn step_limit(app: &App) -> f32 {
    let plain = run(Script::default(), STOP + BLEND_STEPS);
    let (lying, standing) = (after(app, STOP - 1), after(&plain, STOP + BLEND_STEPS));
    let way = lying
        .bones
        .iter()
        .map(|(bone, pose)| {
            pose.world
                .position
                .distance(standing.bones[bone].world.position)
        })
        .fold(0.0, f32::max);
    2.0 * way / BLEND_STEPS as f32 + 0.03
}

fn moves_the_hero_to_the_hips(world: &mut World) {
    let hips = after_hips(world);
    let hero = named(world, "Hero");
    let mut transform = *world.get_component::<Transform3D>(hero).unwrap();
    transform.position.x = hips.x;
    transform.position.z = hips.z;
    world.insert_component(hero, transform);
}

fn after_hips(world: &World) -> Vec3 {
    let hips = named(world, "Hips");
    let body = world.get_resource::<PhysicsWorld3D>().unwrap().body(hips);
    let position = body.unwrap().translation();
    Vec3::new(position.x, position.y, position.z)
}

fn resets_the_hero(world: &mut World) {
    let id = named(world, "Hero").to_u64();
    command(
        world,
        json!({ "type": "reset_physics_interpolation", "id": id }),
    );
}

fn teleports_the_hero(world: &mut World) {
    let hero = named(world, "Hero");
    let mut transform = *world.get_component::<Transform3D>(hero).unwrap();
    transform.position.x += JUMP;
    world.insert_component(hero, transform);
    resets_the_hero(world);
}

/// Each bone has the bits of the clip, and the animation owns it again.
fn assert_clip(limp: &App, step: u32) {
    let plain = run(Script::default(), step);
    let (limp_bones, plain_bones) = (&after(limp, step).bones, &after(&plain, step).bones);
    for (bone, pose) in plain_bones {
        assert_eq!(limp_bones[bone].local, pose.local, "step {step}: {bone}");
    }
    for part in PARTS {
        let entity = named(&limp.world, part);
        assert!(
            limp.world.get_component::<ClipPose>(entity).is_none(),
            "{part}"
        );
        assert!(
            limp.world.get_component::<BlendBack>(entity).is_none(),
            "{part}"
        );
        let kind = limp
            .world
            .get_component::<Body>(entity)
            .map(|body| body.kind);
        assert_eq!(kind, Some(BodyKind::Kinematic), "{part}");
    }
}

/// The picture at the start of the frame shows each part where the last frame left it.
fn assert_smooth_picture(app: &App, step: u32) {
    let before = after(app, step - 1);
    for part in PARTS {
        let entity = named(&app.world, part);
        let shown = drawn(&app.world, entity, 0.0);
        let left = before.bones[part].world.position;
        assert!(
            shown.distance(left) < 1e-3,
            "{part} is drawn at {shown} and not at {left}"
        );
    }
}

#[test]
fn a_ragdoll_gets_back_to_its_clip_with_no_jump() {
    let end = STOP + BLEND_STEPS;
    let app = fall_then(vec![stop(BLEND)], STEPS);
    let limit = step_limit(&app);
    for step in STOP..=end {
        let moved = largest_move(&app, step);
        assert!(moved < limit, "step {step}: a bone moves {moved} m");
    }
    let lying = after(&app, STOP - 1).bones["Hips"].world.position;
    assert!(lying.y < 0.5, "the hips lie at {lying}");
    assert_clip(&app, end + 1);
}

#[test]
fn the_limbs_keep_their_length_in_the_blend() {
    let app = fall_then(vec![stop(BLEND)], STOP + BLEND_STEPS);
    for step in STOP..STOP + BLEND_STEPS {
        let bones = &after(&app, step).bones;
        let leg = bones["Leg"]
            .world
            .position
            .distance(bones["Hips"].world.position);
        let rest = Vec3::new(0.15, -0.1, 0.0).length();
        assert!((leg - rest).abs() < 1e-3, "step {step}: the leg is {leg} m");
    }
}

/// The pose of `part` in the space of `above`, in the world of `snapshot`.
fn relative(snapshot: &Snapshot, part: &str, above: &str) -> (Quat, Vec3) {
    let world = |bone: &str| {
        let pose = snapshot.bones[bone].world;
        Mat4::from_scale_rotation_translation(pose.scale, pose.rotation, pose.position)
    };
    let (_, rotation, position) =
        (world(above).inverse() * world(part)).to_scale_rotation_translation();
    (rotation, position)
}

/// Each part is half way from its pose after the physics step `kept` to its clip, in the space of
/// the part above, or of the root node of the model for the hips, after the step `step`.
fn assert_half_way(app: &App, kept: u32, step: u32) {
    let plain = run(Script::default(), step);
    let pairs = [
        ("Hips", ROOT),
        ("Chest", "Hips"),
        ("Arm", "Chest"),
        ("Leg", "Hips"),
    ];
    for (part, above) in pairs {
        let (kept_turn, kept_place) = relative(after(app, kept), part, above);
        let (clip_turn, clip_place) = relative(after(&plain, step), part, above);
        let (turn, place) = relative(after(app, step), part, above);
        let half_place = kept_place.lerp(clip_place, 0.5);
        let half_turn = kept_turn.slerp(clip_turn, 0.5);
        assert!(
            place.distance(half_place) < 1e-4,
            "{part} is at {place}, not {half_place}"
        );
        let angle = turn.angle_between(half_turn);
        assert!(angle < 1e-3, "{part} is {angle} rad from the half turn");
    }
}

#[test]
fn each_part_blends_in_the_space_of_the_part_above_it() {
    // A blend of two steps is half way after its first step.
    let app = fall_then(vec![stop(2.0 * DT)], STOP);
    assert_half_way(&app, STOP - 1, STOP);
}

#[test]
fn a_game_moves_the_character_to_the_hips_and_stops_in_one_step_in_any_order() {
    let orders: [Vec<Edit>; 5] = [
        vec![moves_the_hero_to_the_hips, stops],
        vec![stops, moves_the_hero_to_the_hips],
        vec![moves_the_hero_to_the_hips, resets_the_hero, stops],
        vec![stops, moves_the_hero_to_the_hips, resets_the_hero],
        vec![moves_the_hero_to_the_hips, stops, stops_shorter],
    ];
    for order in orders {
        let app = fall_then_edits(order, STOP);
        let (moved, limit) = (largest_move(&app, STOP), step_limit(&app));
        assert!(moved < limit, "a bone moves {moved} m at the stop");
        let hero = |snapshot: &Snapshot| snapshot.bones[ROOT].world.position;
        let jump = hero(after(&app, STOP)).distance(hero(after(&app, STOP - 1)));
        assert!(jump > 2.0 * limit, "the character moves only {jump} m");
        assert_smooth_picture(&app, STOP);
    }
}

fn turns_the_hero(world: &mut World) {
    let hero = named(world, "Hero");
    let mut transform = *world.get_component::<Transform3D>(hero).unwrap();
    transform.rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * transform.rotation;
    world.insert_component(hero, transform);
}

/// How far each part is drawn at half of the step from the middle of the poses at its ends.
fn arc_of_the_step(app: &App) -> f32 {
    PARTS
        .iter()
        .map(|part| {
            let entity = named(&app.world, part);
            let (start, end) = (
                drawn(&app.world, entity, 0.0),
                drawn(&app.world, entity, 1.0),
            );
            drawn(&app.world, entity, 0.5).distance(start.lerp(end, 0.5))
        })
        .fold(0.0, f32::max)
}

#[test]
fn the_picture_of_the_stop_step_goes_straight_after_a_move_to_the_hips() {
    let cases: [(&str, Vec<Edit>); 3] = [
        ("a move", vec![moves_the_hero_to_the_hips, stops]),
        (
            "a move, a turn and a reset",
            vec![
                moves_the_hero_to_the_hips,
                turns_the_hero,
                resets_the_hero,
                stops,
            ],
        ),
        (
            "a stop, a move, a turn and a reset",
            vec![
                stops,
                moves_the_hero_to_the_hips,
                turns_the_hero,
                resets_the_hero,
            ],
        ),
    ];
    for (case, edits) in cases {
        let app = fall_then_edits(edits, STOP);
        let arc = arc_of_the_step(&app);
        assert!(arc < 5e-3, "with {case}, a part leaves the line by {arc} m");
    }
}

#[test]
fn a_move_and_a_turn_to_the_hips_with_no_reset_draw_an_arc_for_one_step() {
    let edits: [Edit; 3] = [moves_the_hero_to_the_hips, turns_the_hero, stops];
    let app = fall_then_edits(edits, STOP);
    // The render mixes the local poses, so the parts turn around the character in this step. The
    // docs give this number.
    let arc = arc_of_the_step(&app);
    assert!(
        (0.14..0.16).contains(&arc),
        "a part leaves the line by {arc} m"
    );
}

#[test]
fn a_stop_in_on_trigger_enter_starts_at_the_pose_of_its_step() {
    // The rig still falls 15 steps after the start, so the pose of each step is new.
    let stop_at = START + 15;
    let mut script = Script::default();
    script.fixed.insert(START, vec![start()]);
    script.physics.insert(stop_at, vec![stop(2.0 * DT)]);
    let app = run(script, stop_at + 1);
    let hips = |step: u32| after(&app, step).bones["Hips"].world.position;
    let fell = hips(stop_at).distance(hips(stop_at - 1));
    assert!(fell > 0.01, "the hips move only {fell} m in the fall");
    assert_half_way(&app, stop_at, stop_at + 1);
    assert_smooth_picture(&app, stop_at + 1);
}

#[test]
fn a_shorter_stop_in_a_blend_gives_no_jump() {
    let mut script = Script::default();
    script.fixed.insert(START, vec![start()]);
    script.fixed.insert(STOP, vec![stop(BLEND)]);
    // At STOP + 10, the blend has 20 of its 30 steps left, so 12 steps is shorter.
    const SHORTER: u32 = 12;
    let end = STOP + 10 + SHORTER;
    script
        .fixed
        .insert(STOP + 10, vec![stop(SHORTER as f32 * DT)]);
    let app = run(script, end);
    let limit = step_limit(&app);
    for step in STOP + 10..=end {
        let moved = largest_move(&app, step);
        assert!(moved < limit, "step {step}: a bone moves {moved} m");
    }
    assert_clip(&app, end);
}

#[test]
fn a_start_in_the_middle_of_a_blend_gives_no_snap() {
    let mut script = Script::default();
    script.fixed.insert(START, vec![start()]);
    script.fixed.insert(STOP, vec![stop(BLEND)]);
    script.fixed.insert(STOP + 10, vec![start()]);
    let app = run(script, STOP + 11);
    // The blend moves the bones at about one speed, and the fall goes on from that speed.
    let blending = (STOP + 1..STOP + 10)
        .map(|step| largest_move(&app, step))
        .fold(0.0, f32::max);
    for step in [STOP + 10, STOP + 11] {
        let moved = largest_move(&app, step);
        assert!(
            moved < 1.5 * blending + 0.01,
            "step {step}: a bone moves {moved} m"
        );
    }
    let (blending, limp) = (after(&app, STOP + 9), after(&app, STOP + 10));
    for part in PARTS {
        let change = limp.linear[part].distance(blending.linear[part]);
        assert!(change < 0.5, "{part} changes its speed by {change} m/s");
        let kind = app
            .world
            .get_component::<Body>(named(&app.world, part))
            .map(|body| body.kind);
        assert_eq!(kind, Some(BodyKind::Dynamic), "{part}");
    }
}

#[test]
fn a_blend_of_zero_gives_the_clip_pose_in_the_next_step() {
    let app = fall_then(vec![stop(0.0)], STOP);
    assert_clip(&app, STOP);
}

#[test]
fn a_teleport_and_a_stop_with_no_blend_give_the_clip_at_the_new_place_in_any_order() {
    let orders: [[Edit; 2]; 2] = [
        [teleports_the_hero, stops_now],
        [stops_now, teleports_the_hero],
    ];
    for order in orders {
        let app = fall_then_edits(order, STOP);
        assert_clip(&app, STOP);
        for part in PARTS {
            let speed = after(&app, STOP).linear[part].length();
            assert!(speed < 1e-3, "{part} has {speed} m/s");
            let entity = named(&app.world, part);
            let history = app.world.get_component::<InterpolatedPose3D>(entity);
            assert!(history.is_none(), "{part} still has a pose history");
        }
    }
}

#[test]
fn a_teleport_in_the_middle_of_a_blend_takes_the_rig_with_the_character() {
    let mut script = Script::default();
    script.fixed.insert(START, vec![start()]);
    script.fixed.insert(STOP, vec![stop(BLEND)]);
    script
        .fixed
        .insert(STOP + 10, vec![Box::new(teleports_the_hero) as Action]);
    let app = run(script, STOP + 10);
    let limit = step_limit(&app);
    let before = after(&app, STOP + 9);
    for part in PARTS {
        let entity = named(&app.world, part);
        let at_jump = before.bones[part].world.position + Vec3::X * JUMP;
        let shown = drawn(&app.world, entity, 0.0);
        assert!(
            shown.distance(at_jump) < limit,
            "{part} is drawn at {shown}"
        );
        let now = after(&app, STOP + 10).bones[part].world.position;
        assert!(now.distance(at_jump) < limit, "{part} is at {now}");
    }
}

#[test]
fn a_stop_in_each_step_ends_the_blend_at_the_time_of_the_first_stop() {
    let plain = run(Script::default(), STOP + BLEND_STEPS);
    let end = |every_step: bool| {
        let mut script = Script::default();
        script.fixed.insert(START, vec![start()]);
        let last = if every_step { STOP + BLEND_STEPS } else { STOP };
        for step in STOP..=last {
            script.fixed.insert(step, vec![stop(0.3)]);
        }
        let app = run(script, STOP + BLEND_STEPS);
        (STOP..=STOP + BLEND_STEPS)
            .find(|&step| {
                after(&app, step).bones["Hips"].local == after(&plain, step).bones["Hips"].local
            })
            .expect("the blend ends")
    };
    let once = end(false);
    assert!(
        once < STOP + BLEND_STEPS,
        "a blend of 0.3 s ends at step {once}"
    );
    assert_eq!(end(true), once);
}

#[test]
fn a_stop_with_no_blend_in_a_blend_gives_the_clip_pose_in_the_next_step() {
    let mut script = Script::default();
    script.fixed.insert(START, vec![start()]);
    script.fixed.insert(STOP, vec![stop(BLEND)]);
    script.fixed.insert(STOP + 5, vec![stop(0.0)]);
    let app = run(script, STOP + 5);
    assert_clip(&app, STOP + 5);
}
