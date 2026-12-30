//! Tests which entity ids Rust tells the scripts to remove.

use std::collections::HashMap;
use std::path::Path;

use phi_core::{EntityHashMap, World};
use phi_input::InputSnapshot;
use phi_ui::UiViewport;
use serde_json::{Map, Value};

use crate::bridge::{RuntimeCommand, StepPayload, WireEntity, WireScriptAttachment};
use crate::quickjs_host::QuickJsHost;
use crate::removed_entities::forget_removed_entities;
use crate::script_phase::ScriptPhase;
use crate::transpile::bundle_script;
use crate::wire_viewport::WireViewport;
use crate::BundleStyle;

#[test]
fn gives_the_ids_of_removed_entities_in_id_order_and_forgets_them() {
    let mut world = World::new();
    let entities: Vec<_> = (0..4).map(|_| world.spawn()).collect();
    let mut world_to_js: EntityHashMap<_> = entities.iter().copied().zip([4, 1, 3, -2]).collect();
    let mut js_to_world: HashMap<_, _> = world_to_js.iter().map(|(&e, &id)| (id, e)).collect();
    world.despawn(entities[0]);
    world.despawn(entities[2]);
    world.despawn(entities[3]);

    let removed = forget_removed_entities(&world, &mut world_to_js, &mut js_to_world);

    assert_eq!(removed, vec![-2, 3, 4]);
    assert_eq!(world_to_js, EntityHashMap::from_iter([(entities[1], 1)]));
    assert_eq!(js_to_world, HashMap::from([(1, entities[1])]));
    assert!(forget_removed_entities(&world, &mut world_to_js, &mut js_to_world).is_empty());
}

fn host() -> QuickJsHost {
    let entry_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/removed_entities/index.ts");
    let bundle = bundle_script(&entry_file, BundleStyle::Readable).expect("the fixture bundles");
    QuickJsHost::new(&bundle).expect("the fixture loads")
}

fn reporter<'a>(id: i64, name: &'a str, props: &'a Map<String, Value>) -> WireEntity<'a> {
    WireEntity {
        id,
        parent: None,
        name: Some(name),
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
        scripts: vec![WireScriptAttachment {
            component: "Reporter",
            props,
        }],
    }
}

/// Runs the update phase of one frame, and gives the messages that the scripts logged.
fn step(
    host: &QuickJsHost,
    frame: u64,
    new_entities: Vec<WireEntity<'_>>,
    dead_ids: &[i64],
) -> Vec<String> {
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
        views: crate::wire_main_views::WireMainViews::from_world(&phi_core::World::new()).unwrap(),
        dead_ids,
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
        last_step_failed: false,
    };
    host.step(&payload)
        .expect("the step runs")
        .into_iter()
        .filter_map(|command| match command {
            RuntimeCommand::Log { message } => Some(message),
            _ => None,
        })
        .collect()
}

#[test]
fn the_scripts_remove_only_the_entities_that_rust_removed() {
    let host = host();
    let props = Map::new();
    let entities = ["first", "second", "third"]
        .into_iter()
        .zip(1..)
        .map(|(name, id)| reporter(id, name, &props))
        .collect();
    assert!(step(&host, 1, entities, &[]).is_empty());

    assert!(step(&host, 2, Vec::new(), &[]).is_empty());
    assert_eq!(
        step(&host, 3, Vec::new(), &[1, 3]),
        ["destroyed first", "destroyed third"]
    );
    assert!(step(&host, 4, Vec::new(), &[]).is_empty());
}

#[test]
fn the_scripts_destroy_dead_entities_in_creation_order() {
    let host = host();
    let props = Map::from_iter([("spawns".to_owned(), Value::from("spawned"))]);
    step(&host, 1, vec![reporter(1, "first", &props)], &[]);
    step(&host, 2, Vec::new(), &[]);

    assert_eq!(
        step(&host, 3, Vec::new(), &[-1, 1]),
        ["destroyed first", "destroyed spawned"]
    );
}
