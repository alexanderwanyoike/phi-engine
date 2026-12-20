use super::support::{Fixture, MODEL};
use phi_core::{Entity, Stage, World};
use phi_scene::{spawn_model, Animator, MarkerEvent, MarkerEvents, ModelInstanceNode, ModelPath};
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

/// A fixture whose root has these markers, with a log of each fixed step.
fn marked(animator: &Value) -> Fixture {
    let mut fixture = Fixture::new();
    let instance: ModelInstanceNode =
        serde_json::from_value(json!({ "model": MODEL, "animator": animator })).unwrap();
    fixture.root = spawn_model(&mut fixture.app.world, &instance, None).unwrap();
    fixture.app.world.insert_resource(Steps {
        root: Some(fixture.root),
        steps: Vec::new(),
    });
    fixture.app.add_system(Stage::FixedPostUpdate, record);
    fixture
}

fn steps(fixture: &Fixture) -> &[(f32, Vec<MarkerEvent>)] {
    &fixture.app.world.get_resource::<Steps>().unwrap().steps
}

#[test]
fn a_marker_fires_in_the_step_in_which_the_clock_passes_it() {
    let mut fixture = marked(&json!({ "markers": { "Move": { "contact": 0.25 } } }));
    fixture.play(fixture.args("Move")).unwrap();
    fixture.app.step_frames(30, DT);
    let steps = steps(&fixture);
    let fired: Vec<usize> = (0..steps.len())
        .filter(|&index| !steps[index].1.is_empty())
        .collect();
    assert_eq!(fired.len(), 1, "{fired:?}");
    let index = fired[0];
    let before = index
        .checked_sub(1)
        .map_or(0.0, |previous| steps[previous].0);
    assert!(
        before <= 0.25 && 0.25 < steps[index].0,
        "{before} {}",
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
