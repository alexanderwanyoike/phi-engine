use std::path::Path;

use phi_scene::{Body, BodyKind, Collider2D, Collider3D};
use phi_ui::UiViewport;

use crate::bridge::{RuntimeCommand, StepPayload, WireEntity};
use crate::quickjs_host::QuickJsHost;
use crate::script_phase::ScriptPhase;
use crate::transpile::bundle_script;
use crate::wire_body_pose::{WireBodyPose2D, WireBodyPose3D, WireBodyPoses};
use crate::wire_viewport::WireViewport;
use crate::BundleStyle;

fn step<'a>(
    host: &QuickJsHost,
    frame: u64,
    new_entities: Vec<WireEntity<'a>>,
    poses: WireBodyPoses,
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
        local_reads: Vec::new(),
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
        rig_updates: Vec::new(),
        new_entities,
        body_poses: poses.three,
        body_poses_2d: poses.two,
        physics_events: Vec::new(),
        marker_events: Vec::new(),
        interpolated_poses: Vec::new(),
        interpolated_poses_2d: Vec::new(),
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
        hidden: false,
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
            joint: None,
        },
        scripts: Vec::new(),
    };
    assert!(step(&host, 1, vec![entity], WireBodyPoses::default()).is_empty());

    let pose = WireBodyPose3D {
        id: 1,
        position: [0.0, -0.1, 0.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        linear_velocity: [0.0, -1.0, 0.0],
        angular_velocity: [0.0; 3],
    };
    let poses = WireBodyPoses {
        three: vec![pose],
        ..WireBodyPoses::default()
    };
    let commands = step(&host, 2, Vec::new(), poses);
    assert!(
        commands.is_empty(),
        "the pose came from physics: {commands:?}"
    );
}

#[test]
fn a_2d_physics_pose_does_not_echo_even_when_it_adds_an_implicit_transform() {
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/item_counter/index.ts");
    let host = QuickJsHost::new(&bundle_script(&entry, BundleStyle::Readable).unwrap()).unwrap();
    let body = Body {
        kind: BodyKind::Dynamic,
        ..Body::default()
    };
    let collider = Collider2D::default();
    let entity = WireEntity {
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
            body: Some(&body),
            collider2d: Some(&collider),
            collider3d: None,
            character_body: None,
            joint: None,
        },
        scripts: Vec::new(),
    };
    assert!(step(&host, 1, vec![entity], WireBodyPoses::default()).is_empty());

    let poses = WireBodyPoses {
        two: vec![WireBodyPose2D {
            id: 1,
            position: [0.0, -0.1],
            rotation: 0.5,
            linear_velocity: [0.0, -1.0],
            angular_velocity: 0.0,
        }],
        ..WireBodyPoses::default()
    };
    let commands = step(&host, 2, Vec::new(), poses);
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
        hidden: false,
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
            joint: None,
        },
        scripts: vec![WireScriptAttachment {
            component: "ColourOnStart",
            props: &props,
        }],
    };
    let commands = step(&host, 1, vec![entity], WireBodyPoses::default());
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
