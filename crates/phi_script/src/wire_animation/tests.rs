use std::path::Path;

use phi_core::Transform3D;
use phi_scene::ModelPath;
use phi_ui::UiViewport;
use serde_json::Map;

use super::{WireAnimatorData, WireAnimatorUpdate};
use crate::bridge::{RuntimeCommand, StepPayload, WireEntity, WireScriptAttachment};
use crate::quickjs_host::QuickJsHost;
use crate::script_phase::ScriptPhase;
use crate::transpile::bundle_script;
use crate::wire_transforms::WireTransform3D;
use crate::wire_viewport::WireViewport;
use crate::BundleStyle;

fn wire_entity(id: i64, parent: Option<i64>, name: &str) -> WireEntity<'_> {
    WireEntity {
        id,
        parent,
        name: Some(name),
        tag: None,
        animator: None,
        particles: None,
        transform2d: None,
        transform3d: Some(WireTransform3D::from(&Transform3D::default())),
        render: Default::default(),
        physics: Default::default(),
        scripts: Vec::new(),
    }
}

fn animator(path: &ModelPath, time: f32) -> WireAnimatorData {
    let mut animator = WireAnimatorData::idle(&phi_scene::AnimatorState::idle(path), &[]);
    animator.state.clip = Some("Run".to_owned());
    animator.state.from = Some(path.to_string());
    animator.state.time = time;
    animator.state.length = 1.0;
    animator
}

fn step(
    host: &QuickJsHost,
    frame: u64,
    entities: Vec<WireEntity<'_>>,
    updates: Vec<WireAnimatorUpdate>,
    rejected: &[i64],
) -> Vec<RuntimeCommand> {
    host.step(&StepPayload {
        phase: ScriptPhase::Update,
        dt: 1.0 / 60.0,
        fixed_dt: 1.0 / 60.0,
        fixed_fraction: 0.0,
        interpolation_enabled: true,
        elapsed: frame as f64 / 60.0,
        frame,
        paused: false,
        pause_reason: None,
        input: Default::default(),
        viewport: WireViewport::from(&UiViewport::default()),
        ui_events: Vec::new(),
        can_quit: false,
        collision_layers: vec!["default".to_owned()].into(),
        views: crate::wire_main_views::WireMainViews::from_world(&phi_core::World::new()).unwrap(),
        sound_paths: None,
        audio: None,
        saves: None,
        settings_save: phi_storage::SettingsState::None,
        vibration: crate::wire_vibration::WireVibration::default(),
        display: None,
        new_entities: entities,
        image_sizes: Default::default(),
        prefabs: None,
        asset_states: &[],
        animation_models: None,
        animator_updates: updates,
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
        rejected_spawns: rejected,
        dead_ids: &[],
        last_step_failed: false,
    })
    .unwrap()
}

#[test]
fn rejected_spawn_callbacks_read_the_current_animator_snapshot() {
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/animator/index.ts");
    let host = QuickJsHost::new(&bundle_script(&entry, BundleStyle::Readable).unwrap()).unwrap();
    let props = Map::new();
    let mut actor = wire_entity(1, None, "actor");
    actor.scripts.push(WireScriptAttachment {
        component: "RejectedSpawnController",
        props: &props,
    });
    let path = ModelPath::new("assets/models/strip.glb").unwrap();
    let mut model = wire_entity(2, Some(1), "body");
    model.animator = Some(animator(&path, 0.1));
    let commands = step(&host, 1, vec![actor, model], Vec::new(), &[]);
    let rejected = commands
        .iter()
        .find_map(|command| match command {
            RuntimeCommand::Spawn { local_id, .. } => Some(*local_id),
            _ => None,
        })
        .unwrap();
    let commands = step(
        &host,
        2,
        Vec::new(),
        vec![WireAnimatorUpdate {
            id: 2,
            animator: animator(&path, 0.8),
        }],
        &[rejected],
    );
    for command in &commands {
        if let RuntimeCommand::LifecycleError { message } = command {
            panic!("{message}");
        }
    }
    assert!(commands
        .iter()
        .any(|command| matches!(command, RuntimeCommand::SyncEntity {
        id: 1, transform3d: Some(transform), ..
    } if transform.x == 9.0)));
}

#[test]
fn only_the_animator_data_contains_the_model_in_entity_and_prefab_wire_data() {
    use crate::bridge::serialize_world_entities;
    use crate::wire_prefab::WirePrefabNode;
    use phi_core::World;
    use phi_scene::{Animator, AnimatorState, EntityNode, ExpandedPrefabNode, ModelInstance};

    let path = ModelPath::new("assets/models/strip.glb").unwrap();
    let mut world = World::new();
    let root = world.spawn();
    world.insert_component(
        root,
        ModelInstance {
            view_layer: None,
            path: path.clone(),
            hidden: false,
        },
    );
    world.insert_component(root, Animator::new(path.clone()));
    let entities = serialize_world_entities(
        &world,
        &mut Default::default(),
        &mut Default::default(),
        &mut 1,
        0,
    )
    .unwrap();
    let live = serde_json::to_value(&entities[0]).unwrap();
    let expanded = ExpandedPrefabNode {
        parent_index: None,
        entity: EntityNode::default(),
        animator: Some(AnimatorState::idle(&path)),
        animator_targets: Vec::new(),
        rig: None,
    };
    let prefab = serde_json::to_value(WirePrefabNode::from(&expanded)).unwrap();
    for value in [live, prefab] {
        assert_eq!(value["animator"]["model"], path.to_string());
        assert!(value.get("model").is_none(), "{value}");
    }
}
