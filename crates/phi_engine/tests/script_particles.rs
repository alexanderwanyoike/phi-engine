//! Scripts control the particles of an entity with `phi-engine/particles`.

mod script_particles_game;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::Color;
use phi_particles::ParticleWorld;
#[cfg(feature = "live_tools")]
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{ParticleEffect, Particles};
use serde_json::json;
#[cfg(feature = "live_tools")]
use serde_json::Value;

use script_particles_game::*;

#[test]
fn script_stops_and_plays_rift_sparks() {
    let mut app = start(&[("Gate", RIFT_SPARKS, &["RiftGate", "GateSwitch"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert!(!particles(&app, "Gate").playing, "the gate closes");
    assert_eq!(
        counts(&app, "Gate"),
        vec![0],
        "a closed gate spawns no sparks"
    );
    app.step_frames(1, DT);
    assert!(particles(&app, "Gate").playing, "the gate opens");
    assert_eq!(
        counts(&app, "Gate"),
        vec![10],
        "an open gate spawns 10 sparks in a step"
    );
    app.step_frames(1, DT);
    assert_eq!(
        counts(&app, "Gate"),
        vec![10],
        "the live sparks stay after a close"
    );
    app.step_frames(1, DT);
    assert_eq!(counts(&app, "Gate"), vec![20]);
    assert_eq!(script_error(&app), None);
}

#[test]
fn particles_getters_read_the_state_from_the_start_of_the_phase() {
    let mut app = start(&[("Gate", RIFT_SPARKS, &["SparkProbe"])]);
    app.step_frames(3, DT);
    assert_eq!(script_error(&app), None);
    let state = |playing: bool, count: u32| {
        json!({
            "effect": RIFT_SPARKS, "playing": playing, "finished": false,
            "tint": [1, 1, 1, 1], "name": "sparks", "emitting": true, "count": count,
        })
    };
    assert_eq!(
        reports(&app),
        vec![
            json!({ "update": 1, "before": state(true, 0), "after": state(true, 0) }),
            json!({ "update": 2, "before": state(true, 10), "after": state(true, 10) }),
            json!({ "update": 3, "before": state(false, 10), "after": state(false, 10) }),
        ]
    );
}

#[test]
fn the_wraith_compresses_its_plume_and_trails_ink() {
    let mut app = start(&[("Wraith", WRAITH_INK, &["WraithDash"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    let emitters = &particles(&app, "Wraith").emitters;
    let compressed = patch(json!({ "spread_degrees": 6, "speed": [0.1, 0.2] }));
    assert_eq!(emitters.get("plume"), Some(&compressed));
    assert_eq!(
        emitters.get("trail"),
        Some(&patch(json!({ "emitting": true })))
    );
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(particles(&app, "Wraith").emitters.get("plume"), None);
    let wraith = named(&app, "Wraith");
    let instance = app
        .world
        .get_resource::<ParticleWorld>()
        .unwrap()
        .instance(wraith)
        .unwrap();
    assert_eq!(instance.emitters()[0].desc().spread_degrees, 30.0);
    assert_eq!(counts(&app, "Wraith"), vec![20, 20]);
}

#[test]
fn a_script_bursts_tints_and_clears_an_effect() {
    let mut app = start(&[("Hit", HIT_BURST, &["HitFlash"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(counts(&app, "Hit"), vec![5]);
    assert_eq!(
        particles(&app, "Hit").tint,
        Color::rgba(1.0, 0.5, 0.25, 1.0)
    );
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(counts(&app, "Hit"), vec![0]);
}

#[test]
fn wrong_particles_calls_throw_at_the_call() {
    let mut app = start(&[("Wraith", WRAITH_INK, &["CallErrors"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert!(particles(&app, "Wraith").emitters.is_empty());
}

#[cfg(feature = "live_tools")]
#[test]
fn a_script_and_an_agent_make_the_same_particles_changes() {
    let mut scripted = start(&[("Wraith", WRAITH_INK, &["InkTwin"])]);
    scripted.step_frames(2, DT);
    assert_eq!(script_error(&scripted), None);

    let mut driven = start(&[("Wraith", WRAITH_INK, &[])]);
    let id = named(&driven, "Wraith").to_u64();
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(folder.path()));
    let calls = [
        (
            "particles.set",
            json!({ "id": id, "tint": [1, 0.5, 0.25, 1] }),
        ),
        (
            "particles.set_emitter",
            json!({ "id": id, "emitter": "plume", "set": every_field() }),
        ),
        (
            "particles.set_emitter",
            json!({ "id": id, "emitter": "trail", "set": { "emitting": true } }),
        ),
        (
            "particles.burst",
            json!({ "id": id, "emitter": "trail", "count": 3 }),
        ),
    ];
    for (method, params) in calls {
        rpc.dispatch(&mut driven, method, params)
            .unwrap_or_else(|error| panic!("{method}: {error}"));
    }
    driven.step_frames(2, DT);
    assert_eq!(script_error(&driven), None);

    // The handle of the linked image is not in the file form, so the test compares that form.
    let plume = serde_json::to_value(&particles(&scripted, "Wraith").emitters["plume"]).unwrap();
    assert_eq!(plume, serde_json::to_value(patch(every_field())).unwrap());
    assert_eq!(particles(&scripted, "Wraith"), particles(&driven, "Wraith"));
    assert_eq!(counts(&scripted, "Wraith"), counts(&driven, "Wraith"));
    assert!(counts(&driven, "Wraith").iter().all(|count| *count > 0));
}

/// The values of the InkTwin script, in the form of an effect file.
#[cfg(feature = "live_tools")]
fn every_field() -> Value {
    json!({
        "max": 512, "rate": 30, "rate_per_unit": 2, "bursts": [{ "time": 0, "count": 4 }],
        "duration": 2, "loop": true, "prewarm": 0, "lifetime": [0.4, 0.6],
        "emission_shape": { "kind": "ring", "radius": 0.5, "thickness": 0.1 },
        "axis": [0, 0, 1], "direction": [0, 1, 0], "spread_degrees": 20, "speed": 1,
        "inherit_velocity": 0.5, "gravity": [0, -2, 0], "drag": 0.25,
        "radial_acceleration": 1, "tangential_acceleration": -1,
        "size": { "start": [0.1, 0.2], "curve": [[0, 1], [1, 0]] },
        "rotation_degrees": [0, 360], "spin_degrees": 90,
        "color": [[0, [2, 1, 0.5, 1]], [1, [0, 0, 0, 0]]], "alpha": [[0, 1], [1, 0]],
        "emissive": 2, "draw": { "kind": "velocity", "stretch": 0.5 }, "image": INK_IMAGE,
        "filter": "pixelated",
        "flipbook": {
            "columns": 2, "rows": 2, "frames": 3, "fps": 12, "start_frame": 1,
            "random_start": true,
        },
        "blend": "alpha", "space": "world", "soft_distance": 0.25,
    })
}

#[test]
fn get_names_an_effect_with_no_file_path() {
    let mut app = start(&[("Gate", RIFT_SPARKS, &["SparkProbe"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    // The asset server gives a path to each handle that it made. Handles of a second server
    // have the ids 0, 1, 2 and so on, so the first id past the paths of the game has no path.
    let game = app.world.get_resource::<AssetServer>().unwrap();
    let mut other = AssetServer::new(MemoryReader::default());
    let handle = (0..)
        .map(|index| {
            other
                .load::<ParticleEffect>(&format!("assets/effects/{index}.vfx"))
                .unwrap()
        })
        .find(|handle| game.path(*handle).is_none())
        .unwrap();
    let gate = named(&app, "Gate");
    app.world
        .get_component_mut::<Particles>(gate)
        .unwrap()
        .effect = handle;
    app.step_frames(1, DT);
    let game = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(game.path(handle), None, "the step loaded no new asset");
    let error = script_error(&app).unwrap_or_default();
    let expected = "get(Particles.of('assets/effects/rift-sparks.vfx')) found Particles whose \
                    effect has no file path.";
    assert!(error.contains(expected), "{error}");
}
