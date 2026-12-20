use phi_scene::{MarkerEvent, PlayAnimationArgs, StopAnimationArgs};
use serde_json::json;

use crate::layers::rig::{Rig, RIG};
use crate::markers::{logged_steps, spawn_marked};

const DT: f32 = 1.0 / 60.0;

/// A rig whose root has a marker at 0.25 seconds in `Walk`, `Aim` and `Kick`.
fn marked_rig() -> Rig {
    let mut rig = Rig::new();
    let markers = json!({ "markers": {
        "Walk": { "walk": 0.25 }, "Aim": { "aim": 0.25 }, "Kick": { "kick": 0.25 }
    } });
    rig.root = spawn_marked(&mut rig.app, RIG, &markers);
    rig
}

/// Plays a clip from 0 at speed 1, on a layer or on the base.
fn play(rig: &mut Rig, clip: &str, layer: Option<&str>) {
    let args = PlayAnimationArgs {
        speed: 1.0,
        time: None,
        layer: layer.map(str::to_owned),
        ..rig.args(clip)
    };
    rig.play(args).unwrap();
}

fn events(rig: &Rig) -> Vec<MarkerEvent> {
    logged_steps(&rig.app)
        .iter()
        .flat_map(|(_, events)| events.clone())
        .collect()
}

/// The layer, the name and the weight of each event.
fn fired(rig: &Rig) -> Vec<(Option<String>, String, f32)> {
    events(rig)
        .into_iter()
        .map(|event| (event.layer, event.name.to_string(), event.weight))
        .collect()
}

#[test]
fn a_layer_event_gives_the_layer_name_and_the_main_weight_times_the_layer_weight() {
    let mut rig = marked_rig();
    rig.set_layer(rig.layer("upper", &["Spine"], Some(0.5)))
        .unwrap();
    play(&mut rig, "Aim", Some("upper"));
    rig.app.step_frames(30, DT);
    assert_eq!(
        fired(&rig),
        [(Some("upper".to_owned()), "aim".to_owned(), 0.5)]
    );
}

#[test]
fn a_crossfade_on_a_layer_gives_the_fade_in_weight_times_the_layer_weight() {
    let mut rig = Rig::new();
    let markers = json!({ "markers": { "Aim": { "aim": 0.11 } } });
    rig.root = spawn_marked(&mut rig.app, RIG, &markers);
    rig.set_layer(rig.layer("upper", &["Spine"], Some(0.5)))
        .unwrap();
    play(&mut rig, "Bend", Some("upper"));
    rig.app.step_frames(6, DT);
    rig.play(PlayAnimationArgs {
        crossfade: 0.5,
        speed: 1.0,
        time: None,
        ..rig.on_layer("Aim", "upper")
    })
    .unwrap();
    rig.app.step_frames(30, DT);
    let fired = fired(&rig);
    assert_eq!(fired.len(), 1, "{fired:?}");
    // The seventh step of the 0.5 second fade passes 0.11 seconds.
    let weight = 7.0 / 30.0 * 0.5;
    assert!((fired[0].2 - weight).abs() < 1e-4, "{fired:?}");
}

#[test]
fn the_base_fires_before_the_layers_from_the_bottom_to_the_top() {
    let mut rig = marked_rig();
    rig.set_layer(rig.layer("upper", &["Spine"], None)).unwrap();
    rig.set_layer(rig.layer("legs", &["Tip"], None)).unwrap();
    play(&mut rig, "Walk", None);
    play(&mut rig, "Aim", Some("upper"));
    play(&mut rig, "Kick", Some("legs"));
    rig.app.step_frames(30, DT);
    let events = events(&rig);
    let order: Vec<_> = events.iter().map(|event| event.layer.as_deref()).collect();
    assert_eq!(order, [None, Some("upper"), Some("legs")]);
    let step = |name: &str| {
        logged_steps(&rig.app)
            .iter()
            .position(|(_, events)| events.iter().any(|event| &*event.name == name))
    };
    assert_eq!(step("walk"), step("kick"), "one step fires all three");
}

#[test]
fn a_stopped_layer_fires_nothing_while_it_fades_out() {
    let mut rig = marked_rig();
    rig.set_layer(rig.layer("upper", &["Spine"], None)).unwrap();
    play(&mut rig, "Aim", Some("upper"));
    rig.app.step_frames(6, DT);
    rig.stop(StopAnimationArgs {
        id: rig.root.to_u64(),
        layer: "upper".to_owned(),
        crossfade: 0.5,
    })
    .unwrap();
    rig.app.step_frames(30, DT);
    assert_eq!(fired(&rig), []);
}

#[test]
fn a_layer_at_weight_0_fires_with_weight_0() {
    let mut rig = marked_rig();
    rig.set_layer(rig.layer("upper", &["Spine"], Some(0.0)))
        .unwrap();
    play(&mut rig, "Aim", Some("upper"));
    rig.app.step_frames(30, DT);
    assert_eq!(
        fired(&rig),
        [(Some("upper".to_owned()), "aim".to_owned(), 0.0)]
    );
}
