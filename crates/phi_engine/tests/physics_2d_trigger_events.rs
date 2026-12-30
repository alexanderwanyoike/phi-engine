//! A 2D sensor tells the scripts about the bodies that enter and leave it.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D, Transform3D, Vec2};
use phi_engine::LoadedProject;
use phi_scene::{BodyImpulse2D, BodyImpulses2D, Collider2D};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;

fn transform(x: f32, scale: [f32; 2]) -> Value {
    json!({"position": [x, 0], "rotation": 0, "scale": scale, "z": 0})
}

fn collider(layer: &str) -> Value {
    json!({"shape": {"rectangle": {"half_extents": [0.5, 0.5]}}, "layers": [layer]})
}

/// The sensor is 2 units wide at x = 0. The players start outside, and the witness has no body.
fn scene(sensor_kind: &str, players: &[(&str, &str)]) -> Value {
    let mut sensor = collider("sensor");
    sensor["sensor"] = json!(true);
    sensor["mask"] = json!(["player"]);
    let mut entities = vec![json!({
        "name": "Sensor",
        "transform2d": transform(0.0, [2.0; 2]),
        "body": {"kind": sensor_kind},
        "collider2d": sensor,
        "scripts": [{"component": "TriggerProbe", "props": {"digit": 1}}]
    })];
    for (index, (name, layer)) in players.iter().enumerate() {
        entities.push(json!({
            "name": name,
            "transform2d": transform(5.0 + index as f32 * 3.0, [1.0; 2]),
            "body": {"kind": "kinematic"},
            "collider2d": collider(layer),
            "scripts": [{"component": "TriggerProbe", "props": {"digit": index + 2}}]
        }));
    }
    entities.push(json!({
        "name": "Witness",
        "transform3d": {"position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]}
    }));
    json!({"version": 7, "entities": entities})
}

fn build_app(scene: Value) -> App {
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_trigger_events/index.ts");
    LoadedProject::from_sources(
        "[project]\nname='2D trigger events'\n[physics]\nlayers=['sensor','player','ghost']\ngravity_2d=[0,0]\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(script),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn entity(app: &App, name: &str) -> Entity {
    app.world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .unwrap()
        .0
}

fn edit(app: &mut App, name: &str, change: impl FnOnce(&mut Transform2D)) {
    let id = entity(app, name);
    change(app.world.get_component_mut::<Transform2D>(id).unwrap());
}

fn set_x(app: &mut App, name: &str, x: f32) {
    edit(app, name, |transform| transform.position.x = x);
}

fn set_scale(app: &mut App, name: &str, scale: f32) {
    edit(app, name, |transform| transform.scale = Vec2::splat(scale));
}

/// A 1, then the digit of each script that got an enter, and its digit plus 4 for an exit.
fn callback_order(app: &App) -> f32 {
    app.world
        .get_component::<Transform3D>(entity(app, "Witness"))
        .unwrap()
        .scale
        .x
}

fn step(app: &mut App) {
    app.tick(DT);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
}

#[test]
fn all_body_kinds_tell_both_scripts_when_the_player_enters_and_exits() {
    for kind in ["static", "kinematic", "dynamic"] {
        for player_kind in ["static", "kinematic", "dynamic"] {
            let case = format!("{kind} sensor and {player_kind} player");
            let mut document = scene(kind, &[("Player", "player")]);
            document["entities"][1]["body"]["kind"] = json!(player_kind);
            let mut app = build_app(document);
            step(&mut app);
            assert_eq!(callback_order(&app), 1.0, "{case}: outside");
            set_x(&mut app, "Player", 0.0);
            step(&mut app);
            assert_eq!(callback_order(&app), 112.0, "{case}: enter");
            step(&mut app);
            assert_eq!(callback_order(&app), 112.0, "{case}: a quiet step");
            set_x(&mut app, "Player", 5.0);
            step(&mut app);
            assert_eq!(callback_order(&app), 11256.0, "{case}: exit");
        }
    }
}

#[test]
fn removing_a_collider_still_gives_the_exit_to_both_live_entities() {
    let mut app = build_app(scene("static", &[("Player", "player")]));
    set_x(&mut app, "Player", 0.0);
    step(&mut app);
    assert_eq!(callback_order(&app), 112.0, "the player starts inside");
    let sensor = entity(&app, "Sensor");
    app.world.remove_component::<Collider2D>(sensor);
    step(&mut app);
    assert_eq!(callback_order(&app), 11256.0);
}

#[test]
fn a_collider_that_gets_a_new_size_inside_a_sensor_gives_no_event() {
    for resized in [&["Player"][..], &["Sensor"], &["Sensor", "Player"]] {
        for player_kind in ["static", "kinematic", "dynamic"] {
            let mut document = scene("static", &[("Player", "player")]);
            document["entities"][1]["body"]["kind"] = json!(player_kind);
            let mut app = build_app(document);
            set_x(&mut app, "Player", 0.0);
            step(&mut app);
            assert_eq!(callback_order(&app), 112.0, "the player starts inside");
            for scale in [1.5, 0.8] {
                for name in resized {
                    set_scale(&mut app, name, scale);
                }
                step(&mut app);
                assert_eq!(
                    callback_order(&app),
                    112.0,
                    "{resized:?} of a {player_kind} player got the scale {scale}"
                );
            }
            set_x(&mut app, "Player", 5.0);
            step(&mut app);
            assert_eq!(callback_order(&app), 11256.0, "the player leaves one time");
        }
    }
}

#[test]
fn a_new_size_that_leaves_the_sensor_gives_an_exit_and_one_that_reaches_it_gives_an_enter() {
    let mut app = build_app(scene("static", &[("Player", "player")]));
    set_x(&mut app, "Player", 1.4);
    step(&mut app);
    assert_eq!(callback_order(&app), 112.0, "the player starts inside");
    set_scale(&mut app, "Player", 0.2);
    step(&mut app);
    assert_eq!(callback_order(&app), 11256.0, "the small player is outside");
    set_scale(&mut app, "Player", 1.0);
    step(&mut app);
    assert_eq!(
        callback_order(&app),
        1125612.0,
        "the large player is inside"
    );
}

/// The digits of a removed entity cannot come, so only the enter is in the order.
#[test]
fn a_removed_entity_does_not_receive_trigger_events() {
    let mut app = build_app(scene("static", &[("Player", "player")]));
    set_x(&mut app, "Player", 0.0);
    step(&mut app);
    assert_eq!(callback_order(&app), 112.0, "the player starts inside");
    let player = entity(&app, "Player");
    app.world.despawn(player);
    step(&mut app);
    assert_eq!(callback_order(&app), 112.0);
}

#[test]
fn events_of_different_kinds_are_sorted_before_the_entities() {
    let players = [("PlayerA", "player"), ("PlayerB", "player")];
    let mut app = build_app(scene("static", &players));
    set_x(&mut app, "PlayerA", 0.0);
    step(&mut app);
    set_x(&mut app, "PlayerA", 5.0);
    set_x(&mut app, "PlayerB", 0.0);
    step(&mut app);
    assert_eq!(callback_order(&app), 1121356.0, "B enters, then A exits");
}

/// Digits 1 and 2 are the 2D entities, and digits 3 and 4 are the 3D entities. The 3D world steps
/// before the 2D world.
#[test]
fn a_2d_sensor_and_a_3d_sensor_give_their_events_in_the_same_step() {
    let entity_3d = |name: &str, digit: u32, kind: &str, collider: Value| {
        json!({
            "name": name,
            "transform3d": {"position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
            "body": {"kind": kind},
            "collider3d": collider,
            "scripts": [{"component": "TriggerProbe", "props": {"digit": digit}}]
        })
    };
    let mut document = scene("static", &[("Player", "player")]);
    document["entities"][1]["transform2d"] = transform(0.0, [1.0; 2]);
    document["entities"].as_array_mut().unwrap().extend([
        entity_3d("Sensor 3D", 3, "static", json!({"sensor": true})),
        entity_3d("Player 3D", 4, "kinematic", json!({})),
    ]);
    let mut app = build_app(document);
    step(&mut app);
    assert_eq!(callback_order(&app), 13412.0);
    step(&mut app);
    assert_eq!(callback_order(&app), 13412.0, "no event stays in the list");
}

#[test]
fn a_fast_body_that_crosses_a_thin_sensor_in_one_step_gives_an_enter_and_then_an_exit() {
    for ccd in [false, true] {
        let mut document = scene("static", &[("Player", "player")]);
        document["entities"][0]["transform2d"] = transform(0.0, [0.02, 2.0]);
        document["entities"][1]["transform2d"] = transform(2.0, [1.0; 2]);
        document["entities"][1]["body"] = json!({"kind": "dynamic", "ccd": ccd});
        let mut app = build_app(document);
        step(&mut app);
        assert_eq!(callback_order(&app), 1.0);

        let player = entity(&app, "Player");
        app.world
            .resource_or_default::<BodyImpulses2D>()
            .0
            .push(BodyImpulse2D {
                entity: player,
                impulse: Vec2::new(-240.0, 0.0),
                at: None,
            });
        step(&mut app);

        let transform = app.world.get_component::<Transform2D>(player).unwrap();
        let x = transform.position.x;
        assert!(x < -1.0, "the player is behind the sensor: {x}");
        assert_eq!(callback_order(&app), 11256.0, "ccd: {ccd}");
    }
}

#[test]
fn a_sensor_that_no_longer_detects_the_player_after_an_edit_gives_an_exit() {
    for becomes_solid in [false, true] {
        let mut app = build_app(scene("static", &[("Player", "player")]));
        set_x(&mut app, "Player", 0.0);
        step(&mut app);
        assert_eq!(callback_order(&app), 112.0, "the player starts inside");
        let sensor = entity(&app, "Sensor");
        let collider = app.world.get_component_mut::<Collider2D>(sensor).unwrap();
        if becomes_solid {
            collider.sensor = false;
        } else {
            collider.mask = Some(vec!["ghost".to_owned()]);
        }
        step(&mut app);
        assert_eq!(
            callback_order(&app),
            11256.0,
            "becomes solid: {becomes_solid}"
        );
    }
}

#[test]
fn simultaneous_triggers_are_sorted_by_the_entities_and_respect_the_masks() {
    let mut app = build_app(scene(
        "static",
        &[
            ("PlayerA", "player"),
            ("Ghost", "ghost"),
            ("PlayerB", "player"),
        ],
    ));
    for name in ["PlayerB", "Ghost", "PlayerA"] {
        set_x(&mut app, name, 0.0);
    }
    step(&mut app);
    assert_eq!(callback_order(&app), 11214.0, "the ghost gives no event");
}
