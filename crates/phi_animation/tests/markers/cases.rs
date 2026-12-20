use super::support::{glb, log_of, model_glb, model_glb_named, skin, Fixture, MODEL};
use phi_asset::{AssetPath, AssetServer};
use phi_core::{App, Entity, PauseReason, Stage, Time, World};
use phi_scene::{
    spawn_model, Animator, MarkerEvent, MarkerEvents, ModelInstanceNode, ModelPath,
    PlayAnimationArgs,
};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;

/// The base clock time of the root after each fixed step, and the events of the step.
#[derive(Default)]
struct Steps {
    root: Option<Entity>,
    steps: Vec<(f32, Vec<MarkerEvent>)>,
}

fn record(world: &mut World) {
    let events = world
        .get_resource::<MarkerEvents>()
        .map_or_else(Vec::new, |events| events.0.clone());
    let steps = world.resource_or_default::<Steps>();
    let root = steps.root.expect("the test names the root");
    let time = world
        .get_component::<Animator>(root)
        .and_then(|animator| animator.base.main.as_ref())
        .map_or(0.0, |main| main.time);
    world
        .resource_or_default::<Steps>()
        .steps
        .push((time, events));
}

/// Spawns `model` with these markers and logs each fixed step of the new root.
pub(super) fn spawn_marked(app: &mut App, model: &str, animator: &Value) -> Entity {
    let instance: ModelInstanceNode =
        serde_json::from_value(json!({ "model": model, "animator": animator })).unwrap();
    let root = spawn_model(&mut app.world, &instance, None).unwrap();
    app.world.insert_resource(Steps {
        root: Some(root),
        steps: Vec::new(),
    });
    app.add_system(Stage::FixedPostUpdate, record);
    root
}

/// A fixture whose root has these markers, with a log of each fixed step.
fn marked(animator: &Value) -> Fixture {
    let mut fixture = Fixture::new();
    fixture.root = spawn_marked(&mut fixture.app, MODEL, animator);
    fixture
}

fn steps(fixture: &Fixture) -> &[(f32, Vec<MarkerEvent>)] {
    logged_steps(&fixture.app)
}

pub(super) fn logged_steps(app: &App) -> &[(f32, Vec<MarkerEvent>)] {
    &app.world.get_resource::<Steps>().unwrap().steps
}

/// Plays `Move` with a marker at 0.25 seconds and checks that the marker fires one time, in the
/// step in which the clock passes it.
fn fires_where_the_clock_passes(speed: f32) {
    let mut fixture = marked(&json!({ "markers": { "Move": { "contact": 0.25 } } }));
    fixture
        .play(PlayAnimationArgs {
            speed,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(60, DT);
    let steps = steps(&fixture);
    let fired: Vec<usize> = (0..steps.len())
        .filter(|&index| !steps[index].1.is_empty())
        .collect();
    assert_eq!(fired.len(), 1, "speed {speed}: {fired:?}");
    let index = fired[0];
    let clock = speed * DT * (index + 1) as f32;
    assert!(
        (steps[index].0 - clock).abs() < 1e-4,
        "speed {speed}: the clock is at {} and not at {clock}",
        steps[index].0
    );
    let before = index
        .checked_sub(1)
        .map_or(0.0, |previous| steps[previous].0);
    assert!(
        before <= 0.25 && 0.25 < steps[index].0,
        "speed {speed}: {before} {}",
        steps[index].0
    );
    assert_eq!(
        steps[index].1,
        [MarkerEvent {
            entity: fixture.root,
            layer: None,
            clip: "Move".to_owned(),
            file: ModelPath::new(MODEL).unwrap(),
            name: "contact".into(),
            time: 0.25,
            weight: 1.0,
        }]
    );
}

#[test]
fn a_marker_fires_in_the_step_in_which_the_clock_passes_it() {
    fires_where_the_clock_passes(1.0);
}

#[test]
fn a_marker_fires_in_the_step_in_which_the_clock_passes_it_at_other_speeds() {
    fires_where_the_clock_passes(0.5);
    fires_where_the_clock_passes(2.0);
}

#[test]
fn a_clip_at_speed_0_fires_nothing() {
    let mut fixture = marked(&json!({ "markers": { "Move": { "start": 0.0, "contact": 0.25 } } }));
    fixture
        .play(PlayAnimationArgs {
            speed: 0.0,
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(60, DT);
    assert_eq!(fired_times(&fixture), [] as [f32; 0]);
}

/// The times of all the events in order.
fn fired_times(fixture: &Fixture) -> Vec<f32> {
    steps(fixture)
        .iter()
        .flat_map(|(_, events)| events.iter().map(|event| event.time))
        .collect()
}

#[test]
fn a_looped_clip_fires_its_markers_at_0_and_at_the_end_in_each_cycle() {
    let mut fixture = marked(&json!({
        "markers": { "Move": { "start": 0.0, "middle": 0.5, "end": 1.0 } }
    }));
    fixture
        .play(PlayAnimationArgs {
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(140, DT);
    assert_eq!(fired_times(&fixture), [0.0, 0.5, 1.0, 0.0, 0.5, 1.0, 0.0]);
    let wrap = steps(&fixture)
        .iter()
        .find(|(_, events)| events.len() == 2)
        .expect("the wrap step fires the end and the start");
    let names: Vec<_> = wrap.1.iter().map(|event| &*event.name).collect();
    assert_eq!(names, ["end", "start"]);
}

#[test]
fn a_clip_that_does_not_loop_fires_its_end_marker_one_time() {
    let mut fixture = marked(&json!({ "markers": { "Move": { "middle": 0.5, "end": 1.0 } } }));
    fixture.play(fixture.args("Move")).unwrap();
    fixture.app.step_frames(90, DT);
    assert_eq!(fired_times(&fixture), [0.5, 1.0]);
}

#[test]
fn a_step_that_passes_a_marker_many_times_fires_it_for_each_pass() {
    let mut fixture = marked(&json!({ "markers": { "Move": { "middle": 0.5 } } }));
    fixture
        .play(PlayAnimationArgs {
            looped: true,
            speed: 130.0,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(1, DT);
    assert_eq!(fired_times(&fixture), [0.5, 0.5]);
}

#[test]
fn a_play_with_a_time_fires_nothing_for_the_skipped_range_and_fires_a_marker_at_that_time() {
    let mut fixture = marked(&json!({
        "markers": { "Move": { "skipped": 0.25, "seek": 0.5, "after": 0.75 } }
    }));
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.5),
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(30, DT);
    assert_eq!(fired_times(&fixture), [0.5, 0.75]);
}

#[test]
fn a_seek_to_the_end_of_a_clip_that_does_not_loop_fires_nothing() {
    let mut fixture = marked(&json!({ "markers": { "Move": { "end": 1.0 } } }));
    fixture
        .play(PlayAnimationArgs {
            time: Some(1.0),
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(30, DT);
    assert_eq!(fired_times(&fixture), [] as [f32; 0]);
}

#[test]
fn a_restart_of_a_finished_clip_fires_the_marker_at_0_again() {
    let mut fixture = marked(&json!({ "markers": { "Move": { "start": 0.0 } } }));
    fixture.play(fixture.args("Move")).unwrap();
    fixture.app.step_frames(90, DT);
    fixture.play(fixture.args("Move")).unwrap();
    fixture.app.step_frames(10, DT);
    assert_eq!(fired_times(&fixture), [0.0, 0.0]);
}

#[test]
fn a_replay_of_a_clip_that_still_plays_fires_nothing_two_times() {
    let mut fixture = marked(&json!({ "markers": { "Move": { "start": 0.0, "middle": 0.5 } } }));
    fixture.play(fixture.args("Move")).unwrap();
    fixture.app.step_frames(10, DT);
    fixture.play(fixture.args("Move")).unwrap();
    fixture.app.step_frames(50, DT);
    assert_eq!(fired_times(&fixture), [0.0, 0.5]);
}

/// Plays looped `Move` with markers at 0.25 and 0.75 seconds and holds the fixed steps for
/// frames 10 to 39 with `hold`.
fn held_steps(hold: impl Fn(&mut Time, bool)) -> Vec<(f32, Vec<MarkerEvent>)> {
    let mut fixture = marked(&json!({ "markers": { "Move": { "a": 0.25, "b": 0.75 } } }));
    fixture
        .play(PlayAnimationArgs {
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(10, DT);
    hold(fixture.app.world.resource_or_default::<Time>(), true);
    fixture.app.step_frames(30, DT);
    hold(fixture.app.world.resource_or_default::<Time>(), false);
    fixture.app.step_frames(60, DT);
    steps(&fixture).to_vec()
}

#[test]
fn a_pause_and_a_loading_hold_fire_no_late_markers() {
    let steps = held_steps(|_, _| {});
    let unheld = &steps[..steps.len() - 30];
    let paused = held_steps(|time, on| time.paused = on.then_some(PauseReason::Game));
    assert_eq!(paused, unheld);
    let held = held_steps(|time, on| time.loading_held = on);
    assert_eq!(held, unheld);
}

#[test]
fn markers_at_the_same_time_come_in_name_order_and_after_an_earlier_marker() {
    let mut fixture = marked(&json!({
        "markers": { "Move": { "late": 0.26, "b": 0.255, "a": 0.255, "first": 0.252 } }
    }));
    fixture.play(fixture.args("Move")).unwrap();
    fixture.app.step_frames(30, DT);
    let step = steps(&fixture)
        .iter()
        .find(|(_, events)| !events.is_empty())
        .unwrap();
    let names: Vec<_> = step.1.iter().map(|event| &*event.name).collect();
    assert_eq!(names, ["first", "a", "b", "late"]);
}

#[test]
fn the_markers_of_many_entities_come_in_entity_order() {
    let mut fixture = marked(&json!({ "markers": { "Move": { "contact": 0.25 } } }));
    let mut roots = vec![fixture.root];
    for _ in 0..8 {
        let instance: ModelInstanceNode = serde_json::from_value(json!({
            "model": MODEL,
            "animator": { "markers": { "Move": { "contact": 0.25 } } }
        }))
        .unwrap();
        roots.push(spawn_model(&mut fixture.app.world, &instance, None).unwrap());
    }
    for &root in &roots {
        fixture
            .play(super::support::play_args(root, "Move"))
            .unwrap();
    }
    fixture.app.step_frames(30, DT);
    let entities: Vec<u32> = steps(&fixture)
        .iter()
        .flat_map(|(_, events)| events.iter().map(|event| event.entity.index))
        .collect();
    let mut sorted: Vec<u32> = roots.iter().map(|root| root.index).collect();
    sorted.sort_unstable();
    assert_eq!(entities, sorted);
}

/// Plays looped `Move` with markers through the clip and runs `frames` frames of `dt` seconds.
fn looped_steps(frames: u32, dt: f32) -> Vec<(f32, Vec<MarkerEvent>)> {
    let mut fixture = marked(&json!({
        "markers": { "Move": { "start": 0.0, "a": 0.05, "b": 0.1, "c": 0.125, "d": 0.6 } }
    }));
    fixture
        .play(PlayAnimationArgs {
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(frames, dt);
    steps(&fixture).to_vec()
}

#[test]
fn a_long_frame_of_eight_fixed_steps_fires_each_marker_in_its_own_step() {
    let long = looped_steps(1, 8.0 * DT);
    assert_eq!(long.len(), 8);
    assert_eq!(long, looped_steps(8, DT));
}

#[test]
fn frames_above_eight_fixed_steps_lose_no_marker_and_fire_none_two_times() {
    let long = looped_steps(1, 0.25);
    assert_eq!(long, looped_steps(8, DT));
    assert_eq!(looped_steps(2, 0.25), looped_steps(16, DT));
}

#[test]
fn render_frames_of_1_30_1_60_and_1_144_seconds_give_the_same_fixed_step_markers() {
    let at_60 = looped_steps(120, DT);
    for (frames, dt) in [(60, 1.0 / 30.0), (288, 1.0 / 144.0)] {
        let other = looped_steps(frames, dt);
        let common = at_60.len().min(other.len());
        assert!(common >= 118, "{dt}: {common} steps");
        assert_eq!(other[..common], at_60[..common], "{dt}");
    }
}

fn reload(fixture: &mut Fixture, model: Vec<u8>) {
    fixture.reader.insert(MODEL, model).unwrap();
    let server = fixture.app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(AssetPath::new(MODEL).unwrap().file());
    server.poll();
}

#[test]
fn a_reload_with_a_shorter_clip_warns_one_time_for_each_version_about_a_marker_after_the_end() {
    let mut fixture = marked(&json!({ "markers": { "Move": { "early": 0.2, "late": 0.8 } } }));
    fixture
        .play(PlayAnimationArgs {
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    let log = log_of(|| {
        reload(&mut fixture, model_glb(0.5));
        fixture.app.step_frames(70, DT);
        reload(&mut fixture, model_glb(0.6));
        fixture.app.step_frames(80, DT);
    });
    let warning = |length: f32| {
        format!(
            "{MODEL}: the clip Move is now {length} seconds long. Its marker late at 0.8 seconds \
             is after the end and does not fire."
        )
    };
    assert_eq!(log.matches(&warning(0.5)).count(), 1, "{log}");
    assert_eq!(log.matches(&warning(0.6)).count(), 1, "{log}");
    assert_eq!(fired_times(&fixture), [0.2; 5]);
}

#[test]
fn two_placements_of_a_shorter_clip_give_one_warning() {
    let markers = json!({ "markers": { "Move": { "late": 0.8 } } });
    let mut fixture = marked(&markers);
    let instance: ModelInstanceNode =
        serde_json::from_value(json!({ "model": MODEL, "animator": markers })).unwrap();
    let other = spawn_model(&mut fixture.app.world, &instance, None).unwrap();
    for root in [fixture.root, other] {
        fixture
            .play(PlayAnimationArgs {
                looped: true,
                ..super::support::play_args(root, "Move")
            })
            .unwrap();
    }
    let log = log_of(|| {
        reload(&mut fixture, model_glb(0.5));
        fixture.app.step_frames(10, DT);
    });
    assert_eq!(log.matches("is after the end").count(), 1, "{log}");
}

#[test]
fn a_reload_with_no_clip_of_that_name_warns_one_time_and_fires_nothing() {
    let mut fixture = marked(&json!({ "markers": { "Move": { "early": 0.2 } } }));
    fixture
        .play(PlayAnimationArgs {
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    let log = log_of(|| {
        reload(&mut fixture, model_glb_named(1.0, "Walk"));
        fixture.app.step_frames(120, DT);
    });
    let warning = format!(
        "{MODEL}: the clip Move is not in the file after the reload. Its markers do not fire."
    );
    assert_eq!(log.matches(&warning).count(), 1, "{log}");
    assert_eq!(fired_times(&fixture), [] as [f32; 0]);
}

#[test]
fn in_a_crossfade_only_the_new_main_clip_fires_with_its_fade_in_weight() {
    let mut fixture = marked(&json!({
        "markers": { "Move": { "old": 0.6 }, "Turn": { "new": 0.1 } }
    }));
    fixture.play(fixture.args("Move")).unwrap();
    fixture.app.step_frames(18, DT);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.5,
            ..fixture.args("Turn")
        })
        .unwrap();
    fixture.app.step_frames(40, DT);
    let events: Vec<_> = steps(&fixture)
        .iter()
        .flat_map(|(_, events)| events.clone())
        .collect();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!((events[0].clip.as_str(), &*events[0].name), ("Turn", "new"));
    // The sixth step ends at 0.1 seconds, so the seventh step of the 0.5 second fade passes it.
    assert!(
        (events[0].weight - 7.0 / 30.0).abs() < 1e-4,
        "{}",
        events[0].weight
    );
}

#[test]
fn a_reload_with_no_clips_warns_one_time_and_fires_nothing() {
    let mut fixture = marked(&json!({ "markers": { "Move": { "early": 0.2 } } }));
    fixture
        .play(PlayAnimationArgs {
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    let (root, bin) = skin::skinned_mesh();
    let log = log_of(|| {
        reload(&mut fixture, glb::glb(root, bin));
        fixture.app.step_frames(120, DT);
    });
    let warning = format!(
        "{MODEL}: the clip Move is not in the file after the reload. Its markers do not fire."
    );
    assert_eq!(log.matches(&warning).count(), 1, "{log}");
    assert_eq!(fired_times(&fixture), [] as [f32; 0]);
}
