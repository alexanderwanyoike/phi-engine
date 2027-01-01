//! Entities without script components cost the hook pass of a script phase nothing. Most entities
//! of a level have no script, so a pass that copied the component list of each entity made the
//! scripts slower for each piece of level geometry.

use std::path::Path;
use std::time::{Duration, Instant};

use phi_core::{App, Entity, Transform3D};
use phi_input::InputPlugin;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const ENTITIES: usize = 4_000;
const FRAMES: u32 = 20;
const RUNS: usize = 5;

fn attach(app: &mut App, entity: Entity, component: &str) {
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
}

/// A scene with one scripted mover and many entities, which have the `Idle` script or no script.
fn app(scripted: bool) -> App {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/scriptless_entities/index.ts"),
        )));
    let mover = app.world.spawn();
    app.world.insert_component(mover, Transform3D::default());
    attach(&mut app, mover, "Mover");
    for _ in 0..ENTITIES {
        let entity = app.world.spawn();
        if scripted {
            attach(&mut app, entity, "Idle");
        }
    }
    app
}

/// The time of the frames after the first two, in which the scripts start.
fn frames_time(scripted: bool) -> Duration {
    let mut app = app(scripted);
    app.step_frames(2, 1.0 / 60.0);
    let start = Instant::now();
    app.step_frames(FRAMES, 1.0 / 60.0);
    let elapsed = start.elapsed();
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    elapsed
}

#[test]
fn entities_without_scripts_do_not_slow_the_hook_pass() {
    // The runs alternate, so a slow period of the machine affects both scenes.
    let (plain, scripted) =
        (0..RUNS).fold((Duration::MAX, Duration::MAX), |(plain, scripted), _| {
            (
                plain.min(frames_time(false)),
                scripted.min(frames_time(true)),
            )
        });
    // When the hook pass copied the component list of each entity, the ratio was below 1.6.
    // A change that makes hookless components cheaper also lowers it. Without that fault the ratio is
    // about 3 on a developer computer, but it can be a little below 2 in CI.
    assert!(
        1.8 * plain.as_secs_f64() <= scripted.as_secs_f64(),
        "{ENTITIES} entities took {plain:?} with no script and {scripted:?} with a script that has no hooks"
    );
}
