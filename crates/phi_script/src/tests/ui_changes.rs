//! Tests which interface commands the runtime sends in each step.

use std::path::Path;

use phi_input::InputSnapshot;
use phi_ui::UiViewport;
use serde_json::{Map, Value};

use crate::bridge::{RuntimeCommand, StepPayload, WireEntity, WireScriptAttachment};
use crate::quickjs_host::QuickJsHost;
use crate::script_phase::ScriptPhase;
use crate::transpile::bundle_script;
use crate::wire_viewport::WireViewport;
use crate::BundleStyle;

fn host(fixture: &str) -> QuickJsHost {
    let entry_file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture)
        .join("index.ts");
    let bundle = bundle_script(&entry_file, BundleStyle::Readable).expect("the fixture bundles");
    QuickJsHost::new(&bundle).expect("the fixture loads")
}

/// Runs the update phase of one frame, and gives only the interface commands.
fn step(host: &QuickJsHost, frame: u64, new_entities: Vec<WireEntity<'_>>) -> Vec<RuntimeCommand> {
    step_with(host, frame, new_entities, false)
}

/// Runs a step after a step whose commands Rust could not read.
fn step_after_failure(host: &QuickJsHost, frame: u64) -> Vec<RuntimeCommand> {
    step_with(host, frame, Vec::new(), true)
}

fn step_with(
    host: &QuickJsHost,
    frame: u64,
    new_entities: Vec<WireEntity<'_>>,
    last_step_failed: bool,
) -> Vec<RuntimeCommand> {
    let payload = StepPayload {
        phase: ScriptPhase::Update,
        dt: 1.0 / 60.0,
        fixed_dt: 1.0 / 60.0,
        fixed_fraction: 0.0,
        interpolation_enabled: true,
        elapsed: frame as f64 / 60.0,
        frame,
        paused: false,
        pause_reason: None,
        input: InputSnapshot::default(),
        viewport: WireViewport::from(&UiViewport::default()),
        ui_events: Vec::new(),
        sound_paths: None,
        audio: None,
        saves: None,
        settings_save: phi_storage::SettingsState::None,
        vibration: crate::wire_vibration::WireVibration::default(),
        display: None,
        can_quit: false,
        collision_layers: vec!["default".to_owned()].into(),
        views: crate::wire_main_views::WireMainViews {
            render_textures: vec!["map".to_owned()],
            ..crate::wire_main_views::WireMainViews::from_world(&phi_core::World::new()).unwrap()
        },
        dead_ids: &[],
        new_entities,
        image_sizes: Default::default(),
        prefabs: None,
        asset_states: &[],
        animation_models: None,
        animator_updates: Vec::new(),
        particles_updates: Vec::new(),
        rig_updates: Vec::new(),
        world_links: &[],
        local_transforms: &[],
        entity_updates: Vec::new(),
        local_reads: Vec::new(),
        stale_tree: false,
        removed_ids: &[],
        parent_updates: &[],
        body_poses: Vec::new(),
        body_poses_2d: Vec::new(),
        physics_events: Vec::new(),
        marker_events: Vec::new(),
        interpolated_poses: Vec::new(),
        interpolated_poses_2d: Vec::new(),
        rejected_spawns: &[],
        last_step_failed,
    };
    host.step(&payload)
        .expect("the step runs")
        .into_iter()
        .filter(|command| {
            matches!(
                command,
                RuntimeCommand::UiCreate(_)
                    | RuntimeCommand::UiUpdate { .. }
                    | RuntimeCommand::UiRemove { .. }
            )
        })
        .collect()
}

fn entity_with<'a>(component: &'a str, props: &'a Map<String, Value>) -> WireEntity<'a> {
    WireEntity {
        id: 1,
        parent: None,
        name: None,
        tag: None,
        hidden: false,
        animator: None,
        particles: None,
        transform2d: None,
        transform3d: None,
        render: Default::default(),
        physics: crate::wire_physics_data::WirePhysicsData {
            body: None,
            collider2d: None,
            collider3d: None,
            character_body: None,
            joint: None,
        },
        scripts: vec![WireScriptAttachment { component, props }],
    }
}

#[test]
fn a_step_with_no_change_sends_no_interface_command_and_the_changes_to_one_element_join() {
    let host = host("ui_changes");
    let props = Map::new();
    let created = step(&host, 1, vec![entity_with("NightDisplay", &props)]);
    assert_eq!(
        created.len(),
        3,
        "the layer, the text and the bar: {created:?}"
    );

    let changed = step(&host, 2, Vec::new());
    let [RuntimeCommand::UiUpdate { props, .. }] = changed.as_slice() else {
        panic!("one ui_update for the text: {changed:?}");
    };
    let mut keys: Vec<&str> = props.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["color", "text"]);
    assert_eq!(props["text"], "Night 3 of 3");

    let back = step(&host, 3, Vec::new());
    assert!(
        back.is_empty(),
        "a value that changes back sends nothing: {back:?}"
    );
    let same = step(&host, 4, Vec::new());
    assert!(same.is_empty(), "no change sends nothing: {same:?}");
}

#[test]
fn the_interface_commands_of_a_step_that_rust_could_not_read_come_again() {
    let host = host("ui_changes");
    let props = Map::new();
    let created = step(&host, 1, vec![entity_with("NightDisplay", &props)]);
    assert_eq!(created.len(), 3);
    let again = step_after_failure(&host, 4);
    assert_eq!(again.len(), 3, "the creates come again: {again:?}");

    let changed = step(&host, 2, Vec::new());
    assert_eq!(changed.len(), 1);
    let again = step_after_failure(&host, 4);
    let [RuntimeCommand::UiUpdate { props, .. }] = again.as_slice() else {
        panic!("the update comes again: {again:?}");
    };
    assert_eq!(props["text"], "Night 3 of 3");

    let later = step(&host, 4, Vec::new());
    assert!(later.is_empty(), "{later:?}");
}

#[test]
fn a_child_of_a_moved_container_comes_after_its_parent() {
    let host = host("ui_moves");
    let props = Map::new();
    step(&host, 1, vec![entity_with("MovingRow", &props)]);

    let moved = step(&host, 2, Vec::new());
    let ops: Vec<String> = moved
        .iter()
        .map(|command| match command {
            RuntimeCommand::UiCreate(create) => format!("create {}", create.kind),
            RuntimeCommand::UiRemove { .. } => "remove".to_owned(),
            other => format!("{other:?}"),
        })
        .collect();
    assert_eq!(ops, ["remove", "create row", "create text"]);
}

#[test]
fn image_sources_use_project_names_and_only_changed_values_are_sent() {
    let host = host("ui_images");
    let props = Map::new();
    let created = step(&host, 1, vec![entity_with("InterfaceImages", &props)]);
    let [RuntimeCommand::UiCreate(_), RuntimeCommand::UiCreate(image)] = created.as_slice() else {
        panic!("expected a layer and an image: {created:?}");
    };
    assert_eq!(image.kind, "image");
    assert_eq!(
        image.props["source"],
        serde_json::json!({"render_texture":"map"})
    );
    assert_eq!(image.props["width"], 80);
    assert_eq!(image.props["height"], 40);
    assert_eq!(image.props["tint"], serde_json::json!([1, 1, 1, 1]));
    assert!(
        step(&host, 2, Vec::new()).is_empty(),
        "a source that changes back sends nothing"
    );
    let changed = step(&host, 3, Vec::new());
    let [RuntimeCommand::UiUpdate { props, .. }] = changed.as_slice() else {
        panic!("expected one update: {changed:?}");
    };
    assert_eq!(props.len(), 2);
    assert_eq!(props["source"], "assets/panel.png");
    assert_eq!(props["tint"], serde_json::json!([0.5, 1, 1, 1]));
    let changed = step(&host, 4, Vec::new());
    let [RuntimeCommand::UiUpdate { props, .. }] = changed.as_slice() else {
        panic!("expected one update: {changed:?}");
    };
    assert_eq!(props.len(), 1);
    assert_eq!(props["source"], serde_json::json!({"render_texture":"map"}));
    assert!(
        step(&host, 5, Vec::new()).is_empty(),
        "the same name sends nothing"
    );
}
