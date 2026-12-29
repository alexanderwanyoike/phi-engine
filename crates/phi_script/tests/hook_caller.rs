//! The script runtime knows which component runs a hook, so a marker callback can find its owner.

use std::path::Path;
use std::process::Command;

use phi_core::{App, Entity, Name, Transform2D};
use phi_scene::{
    PhysicsEvent, PhysicsEventKind, PhysicsEvents, ScenePlugin, ScriptAttachment, ScriptComponents,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const DT: f32 = 1.0 / 60.0;

fn fixture_path(file: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/hook_caller")
        .join(file)
}

fn spawn(app: &mut App, name: &str, components: &[&str]) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Name(name.to_owned()));
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(
            components
                .iter()
                .map(|component| ScriptAttachment {
                    component: (*component).to_owned(),
                    props: Default::default(),
                })
                .collect(),
        ),
    );
    entity
}

fn send_event(app: &mut App, kind: PhysicsEventKind, first: Entity, second: Entity) {
    app.world.insert_resource(PhysicsEvents(vec![PhysicsEvent {
        kind,
        first,
        second,
    }]));
}

fn assert_no_error(app: &App) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
}

#[test]
fn each_hook_runs_with_its_component_as_the_caller() {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(fixture_path(
            "index.ts",
        ))));
    let probe = spawn(&mut app, "probe", &["Probe", "Other"]);
    let wall = spawn(&mut app, "wall", &[]);
    spawn(&mut app, "victim", &["Victim"]);

    for kind in [
        PhysicsEventKind::TriggerEnter,
        PhysicsEventKind::TriggerExit,
        PhysicsEventKind::ContactEnter,
        PhysicsEventKind::ContactExit,
    ] {
        send_event(&mut app, kind, probe, wall);
        app.tick(DT);
        assert_no_error(&app);
    }
    let transform = *app.world.get_component::<Transform2D>(probe).unwrap();
    assert_eq!(
        [
            transform.position.x,
            transform.position.y,
            transform.rotation
        ],
        [11111.0, 4.0, 4.0],
        "starts and physics events, fixed updates, frame updates"
    );

    app.world.despawn(probe);
    app.tick(DT);
    assert_no_error(&app);
}

#[test]
fn the_caller_is_null_outside_a_hook_and_returns_after_a_nested_or_failed_hook() {
    let output = Command::new("bun")
        .arg(fixture_path("caller_outside_hooks.ts"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let seen: Vec<Option<String>> = serde_json::from_slice(&output.stdout).unwrap();
    let expected = [
        None,
        Some("outer"),
        Some("inner"),
        Some("outer"),
        Some("outer"),
        None,
        None,
    ];
    assert_eq!(seen, expected.map(|name| name.map(str::to_owned)).to_vec());
}
