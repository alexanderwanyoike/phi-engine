use std::path::Path;

use phi_scene::{Body, BodyKind, Collider3D};
use phi_ui::UiViewport;

use crate::bridge::{RuntimeCommand, StepPayload, WireEntity};
use crate::quickjs_host::QuickJsHost;
use crate::script_phase::ScriptPhase;
use crate::transpile::bundle_script;
use crate::wire_body_pose::WireBodyPose3D;
use crate::wire_viewport::WireViewport;
use crate::BundleStyle;

fn step<'a>(
    host: &QuickJsHost,
    frame: u64,
    new_entities: Vec<WireEntity<'a>>,
    body_poses: Vec<WireBodyPose3D>,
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
        image_sizes: Default::default(),
        prefabs: None,
        world_links: &[],
        local_transforms: &[],
        entity_updates: Vec::new(),
        stale_tree: false,
        removed_ids: &[],
        parent_updates: &[],
        dead_ids: &[],
        sound_paths: None,
        audio: None,
        saves: None,
        settings_save: phi_storage::SettingsState::None,
        vibration: crate::wire_vibration::WireVibration::default(),
        display: None,
        asset_states: &[],
        animation_models: None,
        animator_updates: Vec::new(),
        particles_updates: Vec::new(),
        new_entities,
        body_poses,
        body_poses_2d: Vec::new(),
        physics_events: Vec::new(),
        marker_events: Vec::new(),
        interpolated_poses: Vec::new(),
        rejected_spawns: &[],
        last_step_failed: false,
    })
    .unwrap()
}

#[test]
fn a_physics_pose_does_not_echo_even_when_it_adds_an_implicit_transform() {
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/item_counter/index.ts");
    let host = QuickJsHost::new(&bundle_script(&entry, BundleStyle::Readable).unwrap()).unwrap();
    let body = Body {
        kind: BodyKind::Dynamic,
        ..Body::default()
    };
    let collider = Collider3D::default();
    let entity = WireEntity {
        id: 1,
        parent: None,
        name: None,
        tag: None,
        animator: None,
        particles: None,
        transform2d: None,
        transform3d: None,
        render: Default::default(),
        physics: crate::wire_physics_data::WirePhysicsData {
            body: Some(&body),
            collider2d: None,
            collider3d: Some(&collider),
            character_body: None,
        },
        scripts: Vec::new(),
    };
    assert!(step(&host, 1, vec![entity], Vec::new()).is_empty());

    let pose = WireBodyPose3D {
        id: 1,
        position: [0.0, -0.1, 0.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        linear_velocity: [0.0, -1.0, 0.0],
        angular_velocity: [0.0; 3],
    };
    let commands = step(&host, 2, Vec::new(), vec![pose]);
    assert!(
        commands.is_empty(),
        "the pose came from physics: {commands:?}"
    );
}

#[test]
fn a_visual_edit_keeps_the_initial_quaternion_bits() {
    use crate::bridge::{WireMesh3D, WireScriptAttachment};
    use crate::wire_transforms::WireTransform3D;
    use phi_scene::MeshShape3D;

    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/initial_pose/index.ts");
    let host = QuickJsHost::new(&bundle_script(&entry, BundleStyle::Readable).unwrap()).unwrap();
    let props = serde_json::Map::new();
    let component = std::f32::consts::FRAC_1_SQRT_2.next_down();
    let rotation = [component, 0.0, 0.0, component];
    let body = Body {
        kind: BodyKind::Dynamic,
        ..Body::default()
    };
    let entity = WireEntity {
        id: 1,
        parent: None,
        name: None,
        tag: None,
        animator: None,
        particles: None,
        transform2d: None,
        transform3d: Some(WireTransform3D {
            x: 0.0,
            y: 2.0,
            z: 0.0,
            rotation,
            scale_x: 1.0,
            scale_y: 1.0,
            scale_z: 1.0,
        }),
        render: crate::wire_render_data::WireRenderData {
            mesh3d: Some(WireMesh3D {
                source: phi_scene::MeshFileSource::Shape(MeshShape3D::Cube),
                material: phi_scene::Material {
                    albedo: [0.25, 0.3, 0.4, 1.0],
                    metallic: 0.0,
                    roughness: 0.5,
                    emissive: [0.0; 4],
                    emissive_strength: 0.0,
                    ..phi_scene::Material3D::default()
                        .without_textures()
                        .map_color(phi_core::Color::to_array)
                        .with_file(None)
                },
                visible: true,
            }),
            ..Default::default()
        },
        physics: crate::wire_physics_data::WirePhysicsData {
            body: Some(&body),
            collider2d: None,
            collider3d: None,
            character_body: None,
        },
        scripts: vec![WireScriptAttachment {
            component: "ColourOnStart",
            props: &props,
        }],
    };
    let commands = step(&host, 1, vec![entity], Vec::new());
    let [RuntimeCommand::SyncEntity {
        transform3d: Some(transform),
        ..
    }] = commands.as_slice()
    else {
        panic!("the script sends its colour change: {commands:?}");
    };
    assert_eq!(
        transform.rotation, rotation,
        "a visual edit cannot normalize an accepted quaternion again"
    );
}
