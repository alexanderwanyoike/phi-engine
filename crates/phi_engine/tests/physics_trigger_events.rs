use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Entity, Name, Transform3D, Vec3};
use phi_engine::LoadedProject;
use phi_scene::{Body, BodyImpulse3D, BodyImpulses3D, BodyKind, Collider3D, PrefabInstance};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;

fn transform(x: f32, scale: [f32; 3]) -> Value {
    json!({"position": [x, 0, 0], "rotation": [0, 0, 0, 1], "scale": scale})
}

fn scene(sensor_kind: &str, players: &[(&str, &str)]) -> Value {
    let mut entities = vec![json!({
        "name":"Sensor",
        "transform3d":transform(0.0, [2.0; 3]),
        "body":{"kind":sensor_kind},
        "collider3d":{"sensor":true,"layers":["sensor"],"mask":["player"]},
        "scripts":[{"component":"TriggerProbe","props":{"digit":1}}]
    })];
    for (index, (name, layer)) in players.iter().enumerate() {
        entities.push(json!({
            "name":name,
            "transform3d":transform(5.0 + index as f32 * 3.0,[1.0;3]),
            "body":{"kind":"kinematic"},
            "collider3d":{"layers":[layer]},
            "scripts":[{"component":"TriggerProbe","props":{"digit":index+2}}]
        }));
    }
    entities.push(json!({
        "name":"Witness",
        "transform3d":transform(0.0,[1.0;3]),
        "scripts":[{"component":"TriggerObserver","props":{}}]
    }));
    json!({"version":7,"entities":entities})
}

fn app(sensor_kind: &str, players: &[(&str, &str)]) -> App {
    build_app(scene(sensor_kind, players))
}

fn build_app(scene: Value) -> App {
    build_app_with_prefabs(scene, BTreeMap::new())
}

fn build_app_with_prefabs(scene: Value, prefabs: BTreeMap<String, String>) -> App {
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_trigger_events/index.ts");
    LoadedProject::from_sources(
        "[project]\nname='Trigger events'\n[physics]\nlayers=['sensor','player','ghost']\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        prefabs,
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
        .find(|(_, n)| n.0 == name)
        .unwrap()
        .0
}

fn set_x(app: &mut App, name: &str, x: f32) {
    let id = entity(app, name);
    app.world
        .get_component_mut::<Transform3D>(id)
        .unwrap()
        .position
        .x = x;
}

fn set_scale(app: &mut App, name: &str, scale: f32) {
    let id = entity(app, name);
    app.world
        .get_component_mut::<Transform3D>(id)
        .unwrap()
        .scale = Vec3::splat(scale);
}

/// A 1, then the digit of each script that got an enter, and its digit plus 4 for an exit.
fn callback_order(app: &App) -> f32 {
    app.world
        .get_component::<Transform3D>(entity(app, "Witness"))
        .unwrap()
        .scale
        .x
}

fn witness(app: &App) -> Vec3 {
    app.world
        .get_component::<Transform3D>(entity(app, "Witness"))
        .unwrap()
        .position
}

fn step(app: &mut App) {
    app.tick(DT);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
}

#[test]
fn all_body_kinds_tell_both_scripts_when_the_player_enters_and_exits() {
    for kind in ["static", "kinematic", "dynamic"] {
        for player_kind in ["static", "kinematic", "dynamic"] {
            let mut document = scene(kind, &[("Player", "player")]);
            document["entities"][1]["body"]["kind"] = json!(player_kind);
            let mut app = build_app(document);
            step(&mut app);
            assert_eq!(witness(&app), Vec3::ZERO);
            set_x(&mut app, "Player", 0.0);
            step(&mut app);
            assert_eq!(
                witness(&app),
                Vec3::new(12.0, 0.0, 1.0),
                "both scripts receive enter for {kind} sensor and {player_kind} player"
            );
            step(&mut app);
            assert_eq!(
                witness(&app),
                Vec3::new(12.0, 0.0, 1.0),
                "a quiet step has no physics phase"
            );
            set_x(&mut app, "Player", 5.0);
            step(&mut app);
            assert_eq!(
                witness(&app),
                Vec3::new(12.0, 12.0, 2.0),
                "both scripts receive exit"
            );
        }
    }
}

#[test]
fn removing_a_collider_still_gives_the_exit_to_both_live_entities() {
    let mut app = app("static", &[("Player", "player")]);
    step(&mut app);
    set_x(&mut app, "Player", 0.0);
    step(&mut app);
    assert_eq!(witness(&app), Vec3::new(12.0, 0.0, 1.0));
    let sensor = entity(&app, "Sensor");
    app.world.remove_component::<Collider3D>(sensor);
    step(&mut app);
    assert_eq!(witness(&app), Vec3::new(12.0, 12.0, 2.0));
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
fn a_new_size_inside_a_sensor_keeps_the_events_of_the_other_entities() {
    let mut app = app(
        "static",
        &[
            ("PlayerA", "player"),
            ("PlayerB", "player"),
            ("PlayerC", "player"),
        ],
    );
    set_x(&mut app, "PlayerA", 0.0);
    set_x(&mut app, "PlayerB", 0.0);
    step(&mut app);
    assert_eq!(callback_order(&app), 11213.0, "A and B start inside");

    // A longer list of digits is not exact in an f32.
    set_scale(&mut app, "Witness", 1.0);
    set_scale(&mut app, "PlayerA", 1.5);
    let player_b = entity(&app, "PlayerB");
    app.world.remove_component::<Collider3D>(player_b);
    set_x(&mut app, "PlayerC", 0.0);
    step(&mut app);
    assert_eq!(
        callback_order(&app),
        11457.0,
        "C enters and B exits, and A gives no event"
    );
}

#[test]
fn a_new_size_that_leaves_the_sensor_gives_an_exit_and_one_that_reaches_it_gives_an_enter() {
    let mut app = app("static", &[("Player", "player")]);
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

#[test]
fn a_fast_body_that_crosses_a_thin_sensor_in_one_step_gives_an_enter_and_then_an_exit() {
    for ccd in [false, true] {
        let mut document = scene("static", &[("Player", "player")]);
        document["entities"][0]["transform3d"] = transform(0.0, [0.02, 2.0, 2.0]);
        document["entities"][1]["transform3d"] = transform(2.0, [1.0; 3]);
        document["entities"][1]["body"] = json!({"kind": "dynamic", "ccd": ccd});
        let mut app = build_app(document);
        step(&mut app);
        assert_eq!(witness(&app), Vec3::ZERO);

        let player = entity(&app, "Player");
        app.world
            .resource_or_default::<BodyImpulses3D>()
            .0
            .push(BodyImpulse3D {
                entity: player,
                impulse: Vec3::new(-240.0, 0.0, 0.0),
                at: None,
            });
        step(&mut app);

        let x = app
            .world
            .get_component::<Transform3D>(player)
            .unwrap()
            .position
            .x;
        assert!(x < -1.0, "the player is behind the sensor: {x}");
        assert_eq!(callback_order(&app), 11256.0, "ccd: {ccd}");
    }
}

#[test]
fn a_sensor_that_no_longer_detects_the_player_after_an_edit_gives_an_exit() {
    for becomes_solid in [false, true] {
        let mut app = app("static", &[("Player", "player")]);
        set_x(&mut app, "Player", 0.0);
        step(&mut app);
        assert_eq!(callback_order(&app), 112.0, "the player starts inside");
        let sensor = entity(&app, "Sensor");
        let collider = app.world.get_component_mut::<Collider3D>(sensor).unwrap();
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
fn one_part_of_a_body_leaves_a_sensor_while_another_part_reaches_it() {
    let mut document = scene("static", &[("PlayerA", "player"), ("PlayerB", "player")]);
    let mut parts = [
        document["entities"][1].take(),
        document["entities"][2].take(),
    ];
    for part in &mut parts {
        part.as_object_mut().unwrap().remove("body");
    }
    document["entities"][1] = json!({
        "name": "Holder",
        "transform3d": transform(0.0, [1.0; 3]),
        "body": {"kind": "kinematic"},
        "children": parts,
    });
    document["entities"].as_array_mut().unwrap().remove(2);
    let mut app = build_app(document);
    set_x(&mut app, "PlayerA", 0.0);
    step(&mut app);
    assert_eq!(callback_order(&app), 112.0, "part A starts inside");

    let part = entity(&app, "PlayerA");
    app.world.remove_component::<Collider3D>(part);
    set_x(&mut app, "PlayerB", 0.0);
    step(&mut app);
    assert_eq!(callback_order(&app), 1121356.0, "B enters and A exits");
}

#[test]
fn a_removed_entity_does_not_receive_trigger_events() {
    let mut app = app("static", &[("Player", "player")]);
    step(&mut app);
    set_x(&mut app, "Player", 0.0);
    step(&mut app);
    assert_eq!(witness(&app), Vec3::new(12.0, 0.0, 1.0));
    let player = entity(&app, "Player");
    app.world.despawn(player);
    step(&mut app);
    assert_eq!(witness(&app), Vec3::new(12.0, 0.0, 1.0));
}

#[test]
fn simultaneous_triggers_are_sorted_by_the_entities_and_respect_the_masks() {
    let mut app = app(
        "kinematic",
        &[
            ("PlayerA", "player"),
            ("PlayerB", "player"),
            ("PlayerGhost", "ghost"),
        ],
    );
    step(&mut app);
    for name in ["PlayerGhost", "PlayerB", "PlayerA"] {
        set_x(&mut app, name, 0.0);
    }
    step(&mut app);
    assert_eq!(
        witness(&app),
        Vec3::new(1213.0, 0.0, 1.0),
        "sorted pairs exclude a masked layer"
    );
}

#[test]
fn events_of_different_kinds_are_sorted_before_the_entities() {
    let mut app = app("static", &[("PlayerA", "player"), ("PlayerB", "player")]);
    step(&mut app);
    set_x(&mut app, "PlayerA", 0.0);
    step(&mut app);
    set_x(&mut app, "PlayerA", 5.0);
    set_x(&mut app, "PlayerB", 0.0);
    step(&mut app);
    assert_eq!(
        callback_order(&app),
        1121356.0,
        "enter callbacks precede exit callbacks in one step"
    );
}

#[test]
fn a_receiver_destroyed_by_the_first_callback_does_not_get_the_second_callback() {
    let mut document = scene("static", &[("Player", "player")]);
    document["entities"][0]["scripts"][0]["props"]["destroyOtherOnEnter"] = json!(true);
    let mut app = build_app(document);
    step(&mut app);
    set_x(&mut app, "Player", 0.0);
    step(&mut app);
    assert_eq!(witness(&app), Vec3::new(1.0, 0.0, 1.0));
    assert!(!app
        .world
        .query::<Name>()
        .into_iter()
        .any(|(_, name)| name.0 == "Player"));
}

fn player_exists(app: &App) -> bool {
    app.world
        .query::<Name>()
        .into_iter()
        .any(|(_, name)| name.0 == "Player")
}

#[test]
fn a_receiver_whose_destroy_waits_for_a_set_parent_does_not_get_the_enter() {
    let mut document = scene("static", &[("Player", "player")]);
    let props = &mut document["entities"][0]["scripts"][0]["props"];
    props["destroyOtherOnEnter"] = json!(true);
    props["deferDestroy"] = json!(true);
    let mut app = build_app(document);
    step(&mut app);
    set_x(&mut app, "Player", 0.0);
    step(&mut app);
    assert_eq!(witness(&app), Vec3::new(1.0, 0.0, 1.0));
    assert!(!player_exists(&app));
}

#[test]
fn a_receiver_whose_destroy_waits_for_a_set_parent_does_not_get_the_exit() {
    let mut document = scene("static", &[("Player", "player")]);
    let props = &mut document["entities"][0]["scripts"][0]["props"];
    props["destroyOtherOnExit"] = json!(true);
    props["deferDestroy"] = json!(true);
    let mut app = build_app(document);
    step(&mut app);
    set_x(&mut app, "Player", 0.0);
    step(&mut app);
    set_x(&mut app, "Player", 5.0);
    step(&mut app);
    assert_eq!(witness(&app).y, 1.0);
    assert!(!player_exists(&app));
}

#[test]
fn a_second_sensor_gets_no_enter_for_a_player_whose_destroy_waits() {
    let mut document = scene("static", &[("Player", "player")]);
    let props = &mut document["entities"][0]["scripts"][0]["props"];
    props["destroyOtherOnEnter"] = json!(true);
    props["deferDestroy"] = json!(true);
    let mut second = document["entities"][0].clone();
    second["name"] = json!("Sensor2");
    second["scripts"][0]["props"] = json!({"digit": 3});
    document["entities"].as_array_mut().unwrap().push(second);
    let mut app = build_app(document);
    step(&mut app);
    set_x(&mut app, "Player", 0.0);
    step(&mut app);
    // The events are sorted by the entities, so the first sensor destroys the Player first.
    assert_eq!(witness(&app), Vec3::new(1.0, 0.0, 1.0));
    assert!(!player_exists(&app));
}

#[test]
fn a_player_whose_parent_is_leaving_gets_no_enter() {
    let mut document = scene("static", &[("Player", "player")]);
    let props = &mut document["entities"][0]["scripts"][0]["props"];
    props["destroyOtherOnEnter"] = json!(true);
    props["deferDestroy"] = json!(true);
    props["destroyParent"] = json!(true);
    let player = document["entities"][1].take();
    document["entities"][1] = json!({
        "name": "Holder",
        "transform3d": transform(0.0, [1.0; 3]),
        "children": [player],
    });
    let mut app = build_app(document);
    step(&mut app);
    set_x(&mut app, "Player", 0.0);
    step(&mut app);
    assert_eq!(witness(&app), Vec3::new(1.0, 0.0, 1.0));
    assert!(!player_exists(&app));
}

/// The Player starts in the sensor. The fixed update that destroys it fails, so Rust still has the
/// Player in the physics step, and the step gives an enter. The next script phase, here the trigger
/// phase, sends the despawn again, and the scripts give no callback for a pair with an entity that
/// they destroy.
#[test]
fn a_failed_despawn_before_the_trigger_phase_gives_no_enter_and_removes_the_entity() {
    let mut document = scene("static", &[("Player", "player")]);
    document["entities"][1]["transform3d"] = transform(0.0, [1.0; 3]);
    document["entities"].as_array_mut().unwrap().push(json!({
        "name": "Destroyer",
        "scripts": [{ "component": "FailedDestroyer", "props": {} }]
    }));
    let mut app = build_app(document);
    app.tick(DT);
    assert_only_the_failed_phase(&app);
    assert_eq!(
        witness(&app),
        Vec3::new(0.0, 0.0, 1.0),
        "one trigger phase, and no enter for the Player that the scripts destroyed"
    );
    assert!(!player_exists(&app));
    app.tick(DT);
    assert_only_the_failed_phase(&app);
    assert_eq!(witness(&app), Vec3::new(0.0, 0.0, 1.0), "no later event");
}

/// A later phase that fails would also keep its witness writes from Rust.
fn assert_only_the_failed_phase(app: &App) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime
        .first_error()
        .is_some_and(|error| error.contains("Expected failed phase.")));
    assert_eq!(runtime.last_error(), runtime.first_error());
}

#[test]
fn a_script_layer_edit_reports_the_invalid_name_before_sending_the_collider() {
    let mut document = scene("static", &[("Player", "player")]);
    document["entities"][0]["scripts"] = json!([{"component":"InvalidLayerSync","props":{}}]);
    let mut app = build_app(document);
    app.tick(DT);
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
        .unwrap();
    assert!(
        error.contains("Collider3D.layers[1]")
            && error.contains("unlisted")
            && error.contains("such as"),
        "the layer edit must give the call, the value and an example: {error}"
    );
    let collider = app
        .world
        .get_component::<Collider3D>(entity(&app, "Sensor"))
        .unwrap();
    assert_eq!(collider.layers, ["sensor"]);
}

#[test]
fn malformed_layer_collections_give_a_named_error_before_change_detection() {
    for dimension in [2, 3] {
        for (field, malformed, example) in [
            ("layers", "null", "null"),
            ("layers", "undefined", "undefined"),
            ("mask", "string", "\"player\""),
        ] {
            let mut document = scene("static", &[("Player", "player")]);
            let sensor = document["entities"][0].as_object_mut().unwrap();
            if dimension == 2 {
                sensor.remove("transform3d");
                sensor.remove("collider3d");
                sensor.insert(
                    "transform2d".to_owned(),
                    json!({"position":[0,0],"rotation":0,"scale":[1,1],"z":0}),
                );
                sensor.insert("collider2d".to_owned(), json!({}));
            }
            sensor.insert("scripts".to_owned(), json!([{"component":"InvalidLayerCollection","props":{"dimension":dimension,"field":field,"malformed":malformed}}]));
            let mut app = build_app(document);
            app.tick(DT);
            let error = app
                .world
                .get_resource::<ScriptRuntime>()
                .unwrap()
                .last_error()
                .unwrap();
            assert!(
                error.contains(&format!("Collider{dimension}D.{field}"))
                    && error.contains(example)
                    && error.contains("such as"),
                "the malformed collection must give its field, value and example: {error}"
            );
        }
    }
}

#[test]
fn a_placed_prefab_keeps_its_body_and_sensor_and_sends_trigger_events() {
    let mut document = scene("static", &[("Player", "player")]);
    let mut root = document["entities"][0].take();
    root["collider3d"]["sensor"] = json!(false);
    document["entities"][0] = json!({
        "prefab":"prefabs/sensor.pfb",
        "props":{"Collider3D":{"sensor":true}}
    });
    document["version"] = json!(8);
    let mut app = build_app_with_prefabs(
        document,
        BTreeMap::from([(
            "prefabs/sensor.pfb".to_owned(),
            json!({"version":7,"root":root}).to_string(),
        )]),
    );
    let sensor = entity(&app, "Sensor");
    assert_eq!(
        app.world.get_component::<Body>(sensor).unwrap().kind,
        BodyKind::Static
    );
    let collider = app.world.get_component::<Collider3D>(sensor).unwrap();
    assert!(collider.sensor);
    assert_eq!(collider.layers, ["sensor"]);
    assert_eq!(
        app.world
            .get_component::<PrefabInstance>(sensor)
            .unwrap()
            .path,
        "prefabs/sensor.pfb"
    );

    step(&mut app);
    assert_eq!(witness(&app), Vec3::ZERO);
    set_x(&mut app, "Player", 0.0);
    step(&mut app);
    assert_eq!(witness(&app), Vec3::new(12.0, 0.0, 1.0));
    set_x(&mut app, "Player", 5.0);
    step(&mut app);
    assert_eq!(witness(&app), Vec3::new(12.0, 12.0, 2.0));
}

#[test]
fn a_project_refuses_an_unused_prefab_with_an_unknown_collision_layer() {
    let error = LoadedProject::from_sources(
        "[project]\nname='Trigger events'\n[physics]\nlayers=['sensor','player']\n",
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            json!({"version":8}).to_string(),
        )]),
        BTreeMap::from([(
            "prefabs/sensor.pfb".to_owned(),
            json!({"version":7,"root":{"collider3d":{"sensor":true,"layers":["unknown"]}}})
                .to_string(),
        )]),
        BTreeMap::new(),
        ScriptSource::Watched(Path::new("scripts/index.ts").to_path_buf()),
    )
    .expect_err("all prefab layer names must exist in the project")
    .to_string();
    assert!(
        error.contains("prefabs/sensor.pfb")
            && error.contains("root.collider3d.layers[0]")
            && error.contains("unknown"),
        "{error}"
    );
}

#[test]
fn a_project_refuses_unknown_layers_in_prefab_placement_overrides() {
    let error = LoadedProject::from_sources(
        "[project]\nname='Trigger events'\n[physics]\nlayers=['sensor','player']\n",
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            json!({"version":8,"entities":[{
                "prefab":"prefabs/sensor.pfb",
                "props":{"Collider3D":{"mask":["unknown"]}}
            }]})
            .to_string(),
        )]),
        BTreeMap::from([(
            "prefabs/sensor.pfb".to_owned(),
            json!({"version":7,"root":{"collider3d":{"sensor":true}}}).to_string(),
        )]),
        BTreeMap::new(),
        ScriptSource::Watched(Path::new("scripts/index.ts").to_path_buf()),
    )
    .expect_err("prefab override layer names must exist in the project")
    .to_string();
    assert!(
        error.contains("prefabs/sensor.pfb")
            && error.contains("root.collider3d.mask[0]")
            && error.contains("unknown"),
        "{error}"
    );
}
