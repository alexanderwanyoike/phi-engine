//! The pinned particles of cloth hold on to the first dynamic body above their bones: a ragdoll
//! part, or a body that carries the model (section 7.1 of the cloth design).

mod support;

use phi_core::{App, Entity, Stage, Transform3D, Vec3, World};
use phi_physics::PhysicsWorld3D;
use phi_ragdoll::RagdollPlugin;
use phi_scene::{
    apply_scene_command, world_transform_3d, Body, ClothBody, ClothPin, Collider3D, RigCloth,
    SceneCommand,
};
use serde_json::{json, Value};

use support::cloth_app::{app_of_scene, body, named, particles, play, DT, PINNED_ROWS};
use support::cloth_character::{cape_bones, CAPE_COLUMNS, TAIL_COLUMNS};

/// The pinned particles of the two tails.
const TAIL_PINS: usize = 2 * PINNED_ROWS * TAIL_COLUMNS;
const TORSO_RADIUS: f32 = 0.13;
const TORSO_HALF_HEIGHT: f32 = 0.2;
/// The deepest that a particle centre can go into the torso, the limit of card 6.
const MAX_DEPTH: f32 = 0.006;
const MASS: f32 = 8.0;

fn command(world: &mut World, command: Value) {
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    apply_scene_command(world, command).unwrap();
}

fn with_id(world: &World, name: &str, mut command: Value) -> Value {
    command["id"] = json!(named(world, name).to_u64());
    command
}

fn start(world: &mut World, args: Value) {
    let mut start = with_id(world, "Body", json!({ "type": "start_ragdoll" }));
    start
        .as_object_mut()
        .unwrap()
        .extend(args.as_object().unwrap().clone());
    command(world, start);
}

fn stop(world: &mut World) {
    let stop = with_id(
        world,
        "Body",
        json!({ "type": "stop_ragdoll", "blend": 0.0 }),
    );
    command(world, stop);
}

fn set_cloth(world: &mut World, args: Value) {
    let mut set = with_id(world, "Body", json!({ "type": "set_cloth" }));
    set.as_object_mut()
        .unwrap()
        .extend(args.as_object().unwrap().clone());
    command(world, set);
}

fn push(world: &mut World, name: &str, impulse: Vec3) {
    let push = json!({ "type": "apply_impulse", "impulse": impulse.to_array() });
    let push = with_id(world, name, push);
    command(world, push);
}

fn attachments(app: &App) -> usize {
    app.world
        .get_resource::<PhysicsWorld3D>()
        .unwrap()
        .cloth_attachments()
}

fn place(world: &World, entity: Entity) -> Vec3 {
    Vec3::from(world_transform_3d(world, entity).unwrap().0.translation)
}

/// The largest distance of a pinned particle from its bone, after the last step.
fn pin_gap(world: &World) -> f32 {
    let model = named(world, "Body");
    let cloth = world.get_component::<RigCloth>(model).unwrap();
    let body = world.get_component::<ClothBody>(model).unwrap();
    body.pieces
        .iter()
        .flat_map(|entry| {
            let piece = cloth
                .pieces
                .iter()
                .find(|piece| piece.file.name == entry.name)
                .unwrap();
            piece.bones[..piece.pinned_bones()]
                .iter()
                .zip(&entry.positions)
                .map(|(&bone, &particle)| particle.distance(place(world, bone)))
        })
        .fold(0.0, f32::max)
}

/// The largest pin gap in `steps` steps.
fn largest_gap(app: &mut App, steps: u32) -> f32 {
    (0..steps)
        .map(|_| {
            app.step_frames(1, DT);
            pin_gap(&app.world)
        })
        .fold(0.0, f32::max)
}

fn transform(position: Vec3, scale: f32) -> Value {
    json!({ "position": position.to_array(), "rotation": [0, 0, 0, 1], "scale": [scale, scale, scale] })
}

fn floor() -> Value {
    json!({
        "name": "Floor",
        "transform3d": transform(Vec3::new(0.0, -0.5, 0.0), 1.0),
        "body": { "kind": "static" },
        "collider3d": { "shape": { "box": { "half_extents": [20, 0.5, 20] } }, "layers": ["world"] }
    })
}

fn part(bone: &str, shape: Value, offset: [f32; 3], mass: f32, joint: Option<Value>) -> Value {
    let mut part = json!({ "bone": bone, "shape": shape, "offset": offset, "mass": mass });
    if let Some(joint) = joint {
        part["joint"] = joint;
    }
    part
}

fn sphere(radius: f32) -> Value {
    json!({ "sphere": { "radius": radius } })
}

fn ball() -> Option<Value> {
    Some(json!({ "kind": "ball", "swing_degrees": 60 }))
}

/// The torso capsule, joined to the part above it if `joined`.
fn torso(joined: bool) -> Value {
    let height = 2.0 * (TORSO_HALF_HEIGHT + TORSO_RADIUS);
    let shape = json!({ "capsule": { "radius": TORSO_RADIUS, "height": height } });
    part("Torso", shape, [0.0; 3], MASS, joined.then(ball).flatten())
}

/// A part on `Root` below the torso, so a start from `Torso` leaves a part that the clip moves.
fn root() -> Value {
    part("Root", sphere(0.1), [0.0, 0.4, 0.0], 4.0, None)
}

/// A neck part that the clip `turn` turns.
fn neck() -> Value {
    part("Neck", sphere(0.06), [0.0, 0.08, 0.0], 1.0, ball())
}

fn arms() -> [Value; 2] {
    ["LeftArm", "RightArm"].map(|arm| part(arm, sphere(0.05), [0.0; 3], 1.0, ball()))
}

/// The model `Body` at `at` with `parts`, the tails and also the cape if `cape`. The cloth touches
/// the parts and the floor.
fn model(parts: Vec<Value>, cape: bool, at: Vec3, scale: f32) -> Value {
    let mut node = body();
    node["transform3d"] = transform(at, scale);
    let rig = &mut node["physics_rig"];
    rig["layers"] = json!(["parts"]);
    rig["mask"] = json!(["world", "cloth"]);
    rig["parts"] = json!(parts);
    if cape {
        rig["cloth"].as_array_mut().unwrap().push(json!({
            "name": "cape",
            "bones": cape_bones(),
            "columns": CAPE_COLUMNS,
            "pinned_rows": 1,
        }));
    }
    for piece in rig["cloth"].as_array_mut().unwrap() {
        piece["layers"] = json!(["cloth"]);
        piece["mask"] = json!(["parts", "world"]);
    }
    node
}

fn scene_app(entities: Vec<Value>, clip: &str, after: impl FnOnce(&mut App)) -> App {
    let mut app = app_of_scene(
        entities,
        |app| {
            app.add_plugin(RagdollPlugin);
        },
        after,
    );
    play(&mut app.world, clip);
    app
}

/// A box of 8 kg with no gravity on the layer `world`, with `child` below it.
fn carrier(child: Value, gravity_scale: f32) -> Value {
    json!({
        "name": "Carrier",
        "transform3d": transform(Vec3::ZERO, 1.0),
        "body": { "kind": "dynamic", "gravity_scale": gravity_scale },
        "collider3d": {
            "shape": { "box": { "half_extents": [0.1, 0.1, 0.1] } },
            "density": 1000,
            "layers": ["world"]
        },
        "children": [child]
    })
}

/// The model below the character `Hero`, as in the teleport tests of card 7.
fn hero(model: Value) -> Value {
    json!({
        "name": "Hero",
        "transform3d": transform(Vec3::new(0.0, 1.0, 0.0), 1.0),
        "character_body": {},
        "collider3d": { "shape": { "capsule": { "radius": 0.3, "height": 2 } }, "layers": ["world"] },
        "children": [model]
    })
}

/// Starts the ragdoll of `model` above a floor after 30 steps with `args`, and gives the largest
/// pin gap of the fall and the landing.
fn limp_fall(model: Value, args: Value) -> f32 {
    let mut app = scene_app(vec![model, floor()], "idle", |_| {});
    app.step_frames(30, DT);
    start(&mut app.world, args);
    largest_gap(&mut app, 120)
}

/// The largest pin gap of the tails with target pins, from a start of the ragdoll at `Torso` to the
/// landing on the floor. Measured in the run before the pins held on to a body.
const LIMP_FALL_TARGET_ERROR: f32 = 0.057;
/// The same for the tails on a powered neck that turns, and a hit on the torso.
const POWERED_HIT_TARGET_ERROR: f32 = 0.139;
/// The same for a dynamic root that falls and lands, with a kinematic part and a walk.
const DYNAMIC_ROOT_TARGET_ERROR: f32 = 0.083;

#[test]
fn a_limp_fall_from_the_torso_keeps_the_pins_on_their_bones() {
    let gap = limp_fall(
        model(vec![torso(false)], false, Vec3::ZERO, 1.0),
        json!({ "from": "Torso" }),
    );
    println!("limp fall: gap {gap} m");
    assert!(
        gap < LIMP_FALL_TARGET_ERROR / 2.0,
        "a pin is {gap} from its bone"
    );
}

#[test]
fn a_powered_hit_that_turns_the_neck_keeps_the_pins_on_their_bones() {
    let entities = vec![
        model(vec![torso(false), neck()], false, Vec3::ZERO, 1.0),
        floor(),
    ];
    let mut app = scene_app(entities, "turn", |_| {});
    app.step_frames(10, DT);
    start(&mut app.world, json!({ "strength": 1 }));
    push(&mut app.world, "Torso", Vec3::new(0.0, 0.0, 3.0 * MASS));
    let gap = largest_gap(&mut app, 60);
    println!("powered hit: gap {gap} m");
    assert!(
        gap < POWERED_HIT_TARGET_ERROR / 2.0,
        "a pin is {gap} from its bone"
    );
}

#[test]
fn a_flag_on_a_body_that_flies_at_6_m_s_keeps_its_pins_within_1_cm() {
    let flag = model(vec![], false, Vec3::new(0.0, -1.0, 0.0), 1.0);
    let mut app = scene_app(vec![carrier(flag, 0.0)], "idle", |_| {});
    app.step_frames(30, DT);
    let carrier = named(&app.world, "Carrier");
    let speed = |app: &App| {
        let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
        physics.body(carrier).unwrap().linvel().x
    };
    // The cloth pulls back at the carrier, so a push in each step keeps the speed.
    let mut gap: f32 = 0.0;
    for step in 0..90 {
        let push_by = (6.0 - speed(&app)) * MASS;
        push(&mut app.world, "Carrier", Vec3::X * push_by);
        app.step_frames(1, DT);
        if step >= 30 {
            gap = gap.max(pin_gap(&app.world));
        }
    }
    let speed = speed(&app);
    println!("flight at {speed} m/s: gap {gap} m");
    assert!(speed > 5.9, "the carrier flies at {speed}");
    assert!(gap < 0.01, "a pin is {gap} from its bone");
}

#[test]
fn a_dynamic_root_with_a_kinematic_part_a_cape_on_the_arms_and_a_scaled_model_keep_their_pins() {
    let below_root = model(vec![torso(false)], false, Vec3::new(0.0, -1.0, 0.0), 1.0);
    let mut app = scene_app(vec![carrier(below_root, 1.0), floor()], "walk", |_| {});
    app.world
        .get_component_mut::<Transform3D>(named(&app.world, "Carrier"))
        .unwrap()
        .position
        .y = 1.5;
    let gap = largest_gap(&mut app, 120);
    println!("dynamic root with a kinematic part: gap {gap} m");
    assert!(gap < DYNAMIC_ROOT_TARGET_ERROR / 2.0, "the root: {gap}");

    let mut parts = vec![torso(false)];
    parts.extend(arms());
    let gap = limp_fall(model(parts, true, Vec3::ZERO, 1.0), json!({}));
    println!("cape on the arms: gap {gap} m");
    assert!(gap < LIMP_FALL_TARGET_ERROR / 2.0, "the cape: {gap}");

    let gap = limp_fall(model(vec![torso(false)], false, Vec3::ZERO, 1.5), json!({}));
    println!("scaled model: gap {gap} m");
    assert!(
        gap < LIMP_FALL_TARGET_ERROR / 2.0,
        "the scaled model: {gap}"
    );
}

fn tails_app() -> App {
    let entities = vec![model(vec![torso(false)], false, Vec3::ZERO, 1.0), floor()];
    let mut app = scene_app(entities, "idle", |_| {});
    app.step_frames(30, DT);
    app
}

#[test]
fn a_start_a_stop_and_a_start_again_leave_one_attachment_for_each_pinned_particle() {
    let mut app = tails_app();
    assert_eq!(attachments(&app), 0, "the clip moves the torso");
    start(&mut app.world, json!({}));
    app.step_frames(10, DT);
    assert_eq!(attachments(&app), TAIL_PINS, "a start");
    stop(&mut app.world);
    app.step_frames(10, DT);
    assert_eq!(attachments(&app), 0, "a stop");
    start(&mut app.world, json!({}));
    app.step_frames(10, DT);
    assert_eq!(attachments(&app), TAIL_PINS, "a start again");
}

#[test]
fn a_set_during_a_ragdoll_keeps_the_attachments() {
    let mut app = tails_app();
    start(&mut app.world, json!({}));
    app.step_frames(10, DT);
    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_a", "set": { "damping": 2 } }),
    );
    let gap = largest_gap(&mut app, 30);
    assert_eq!(attachments(&app), TAIL_PINS);
    assert!(
        gap < LIMP_FALL_TARGET_ERROR / 2.0,
        "a pin is {gap} from its bone"
    );
}

#[test]
fn a_pin_that_changes_while_its_piece_is_off_restarts_or_gets_a_set_in_the_same_phase() {
    let mut app = tails_app();
    start(&mut app.world, json!({}));
    app.step_frames(10, DT);
    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_a", "enabled": false }),
    );
    stop(&mut app.world);
    app.step_frames(1, DT);
    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_a", "enabled": true }),
    );
    app.step_frames(1, DT);
    assert_eq!(attachments(&app), 0, "a stop while the piece is off");

    start(&mut app.world, json!({}));
    set_cloth(&mut app.world, json!({ "cloth": "tail_a", "reset": true }));
    app.step_frames(1, DT);
    assert_eq!(attachments(&app), TAIL_PINS, "a start and a restart");

    stop(&mut app.world);
    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_b", "set": { "damping": 2 } }),
    );
    app.step_frames(1, DT);
    assert_eq!(attachments(&app), 0, "a stop and a set");
    assert!(pin_gap(&app.world) < 1.0e-3, "the pins are targets again");
}

#[test]
fn a_holding_body_that_goes_or_gets_a_new_handle_leaves_no_old_attachment() {
    let flag = model(vec![], false, Vec3::new(0.0, -1.0, 0.0), 1.0);
    let mut app = scene_app(vec![carrier(flag, 0.0)], "idle", |_| {});
    app.step_frames(10, DT);
    assert_eq!(attachments(&app), TAIL_PINS);
    let carrier = named(&app.world, "Carrier");
    let body = app.world.remove_component::<Body>(carrier).unwrap();
    let collider = app.world.remove_component::<Collider3D>(carrier).unwrap();
    app.step_frames(2, DT);
    assert_eq!(attachments(&app), 0, "no body");
    app.world.insert_component(carrier, body);
    app.world.insert_component(carrier, collider);
    app.step_frames(2, DT);
    assert_eq!(attachments(&app), TAIL_PINS, "a new handle");
    assert!(pin_gap(&app.world) < 0.01);
}

/// Moves `Hero` by 100 m to the side, as a teleport.
fn teleport(world: &mut World, name: &str) {
    let entity = named(world, name);
    let mut moved = *world.get_component::<Transform3D>(entity).unwrap();
    moved.position.x += 100.0;
    world.insert_component(entity, moved);
    let reset = with_id(
        world,
        name,
        json!({ "type": "reset_physics_interpolation" }),
    );
    command(world, reset);
}

fn hero_app(parts: Vec<Value>) -> App {
    let model = model(parts, false, Vec3::new(0.0, -1.0, 0.0), 1.0);
    let mut app = scene_app(vec![hero(model), floor()], "idle", |_| {});
    app.step_frames(30, DT);
    app
}

#[test]
fn a_teleport_of_a_limp_rig_leaves_the_cloth_and_a_start_from_the_torso_takes_it_along() {
    let limp = |jump: bool| {
        let mut app = hero_app(vec![torso(false)]);
        start(&mut app.world, json!({}));
        app.step_frames(5, DT);
        if jump {
            teleport(&mut app.world, "Hero");
        }
        app.step_frames(5, DT);
        particles(&app.world)
    };
    assert_eq!(limp(true), limp(false), "the limp rig stays");

    let mut app = hero_app(vec![root(), torso(true)]);
    start(&mut app.world, json!({ "from": "Torso" }));
    app.step_frames(5, DT);
    let before = particles(&app.world);
    teleport(&mut app.world, "Hero");
    app.step_frames(1, DT);
    let moved = largest_change(&before, &particles(&app.world), Vec3::X * 100.0);
    assert!(moved < 0.05, "the cloth is {moved} from the full move");
    assert!(pin_gap(&app.world) < 0.01);
}

/// The largest change of a particle from `before` plus `by`.
fn largest_change(before: &[Vec<Vec3>], after: &[Vec<Vec3>], by: Vec3) -> f32 {
    before
        .iter()
        .flatten()
        .zip(after.iter().flatten())
        .map(|(a, b)| b.distance(*a + by))
        .fold(0.0, f32::max)
}

#[derive(Default)]
struct Steps(u32);

const TRIGGER_STEP: u32 = 40;

#[test]
fn a_teleport_of_a_flying_flag_in_on_trigger_enter_moves_the_flag_fully() {
    let flag = model(vec![], false, Vec3::new(0.0, -1.0, 0.0), 1.0);
    let mut app = scene_app(vec![carrier(flag, 0.0)], "idle", |app| {
        app.add_system(Stage::FixedPostUpdate, |world: &mut World| {
            let steps = world.resource_or_default::<Steps>().0 + 1;
            world.insert_resource(Steps(steps));
            if steps == TRIGGER_STEP {
                teleport(world, "Carrier");
            }
        });
    });
    app.step_frames(20, DT);
    push(&mut app.world, "Carrier", Vec3::new(0.0, 0.0, 2.0 * MASS));
    app.step_frames(TRIGGER_STEP - 21, DT);
    let carrier = named(&app.world, "Carrier");
    let local = |world: &World| -> Vec<Vec<Vec3>> {
        let pose = world_transform_3d(world, carrier).unwrap().0.inverse();
        particles(world)
            .iter()
            .map(|piece| piece.iter().map(|&p| pose.transform_point3(p)).collect())
            .collect()
    };
    let before = local(&app.world);
    // The system moves the carrier after the physics step, and the cloth goes with it in the next
    // step. The free rows of the flag swing up to 9 cm in a step on the carrier, so only the
    // pinned rows must keep their places on it.
    app.step_frames(2, DT);
    let x = place(&app.world, carrier).x;
    assert!(x > 99.0, "the carrier is at {x}");
    let pinned = PINNED_ROWS * TAIL_COLUMNS;
    let pinned_rows = |pieces: Vec<Vec<Vec3>>| -> Vec<Vec<Vec3>> {
        pieces
            .into_iter()
            .map(|piece| piece[..pinned].to_vec())
            .collect()
    };
    let change = largest_change(
        &pinned_rows(before),
        &pinned_rows(local(&app.world)),
        Vec3::ZERO,
    );
    assert!(
        change < 0.01,
        "the collar changes by {change} on the carrier"
    );
    let farthest = particles(&app.world)
        .iter()
        .flatten()
        .map(|particle| particle.distance(place(&app.world, carrier)))
        .fold(0.0, f32::max);
    assert!(farthest < 2.0, "a particle is {farthest} from the carrier");
    assert!(pin_gap(&app.world) < 0.01);
}

/// The deepest particle centre in the torso capsule, below 0 outside.
fn depth_in_torso(world: &World) -> f32 {
    let torso = world_transform_3d(world, named(world, "Torso")).unwrap().0;
    particles(world)
        .iter()
        .flatten()
        .map(|&place| {
            let local = torso.inverse().transform_point3(place);
            let along = local.y.clamp(-TORSO_HALF_HEIGHT, TORSO_HALF_HEIGHT);
            TORSO_RADIUS - local.distance(Vec3::Y * along)
        })
        .fold(f32::MIN, f32::max)
}

#[test]
fn tails_that_lie_on_the_torso_stay_on_it_when_the_ragdoll_starts() {
    let mut app = hero_app(vec![root(), torso(true)]);
    // The tails hang at -Z, so a walk to -Z presses them on the torso.
    let hero = named(&app.world, "Hero");
    for _ in 0..30 {
        app.world
            .get_component_mut::<Transform3D>(hero)
            .unwrap()
            .position
            .z -= 1.5 * DT;
        app.step_frames(1, DT);
    }
    start(&mut app.world, json!({ "from": "Torso" }));
    let deepest = (0..90)
        .map(|_| {
            app.step_frames(1, DT);
            depth_in_torso(&app.world)
        })
        .fold(f32::MIN, f32::max);
    println!("tails on the torso: depth {deepest} m");
    assert!(deepest < MAX_DEPTH, "a particle is {deepest} in the torso");
}

#[test]
fn a_collar_inside_its_part_does_not_tremble() {
    // The neck sphere holds the middle columns of the pinned rows, and the first free row only
    // touches it.
    let neck = part("Neck", sphere(0.04), [0.0, -0.025, -0.15], 1.0, ball());
    let mut app = scene_app(
        vec![
            model(vec![torso(false), neck], false, Vec3::ZERO, 1.0),
            floor(),
        ],
        "idle",
        |_| {},
    );
    app.step_frames(30, DT);
    start(&mut app.world, json!({}));
    let fall = largest_gap(&mut app, 120);
    let neck = named(&app.world, "Neck");
    let (mut low, mut high, mut speed) = (f32::MAX, 0.0f32, 0.0f32);
    for _ in 0..240 {
        app.step_frames(1, DT);
        let gap = pin_gap(&app.world);
        (low, high) = (low.min(gap), high.max(gap));
        let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
        speed = speed.max(physics.body(neck).unwrap().linvel().length());
    }
    println!(
        "collar inside the neck: gap in the fall {fall} m, at rest {low} to {high} m, neck speed {speed}"
    );
    // The fall gave 28 mm, near half of the target error, so its limit has a margin.
    assert!(fall < 0.035, "a pin is {fall} from its bone in the fall");
    assert!(high < 0.003, "a pin is {high} from its bone at rest");
    assert!(high - low < 1.0e-3, "the collar trembles by {}", high - low);
    assert!(speed < 0.02, "the neck moves at {speed}");
}

#[test]
fn the_places_of_the_pins_on_a_tumbling_part_keep_their_bits() {
    let mut app = tails_app();
    start(&mut app.world, json!({ "strength": 0 }));
    push(&mut app.world, "Torso", Vec3::new(0.0, 4.0, 3.0) * MASS);
    let pins = |world: &World| {
        world
            .get_component::<ClothBody>(named(world, "Body"))
            .unwrap()
            .pieces[0]
            .pins
            .clone()
    };
    app.step_frames(2, DT);
    let first = pins(&app.world);
    assert!(
        matches!(first[0], ClothPin::Attached { .. }),
        "{:?}",
        first[0]
    );
    // A new place detaches and attaches the particle again, which loses the warm start of the
    // attachment.
    for step in 0..60 {
        app.step_frames(1, DT);
        assert_eq!(pins(&app.world), first, "step {step}");
    }
}
