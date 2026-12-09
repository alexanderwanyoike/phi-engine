use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Entity, Name, Stage, Transform3D, Vec3};
use phi_engine::LoadedProject;
use phi_render::FrameDesc;
#[cfg(feature = "live_tools")]
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{
    apply_scene_command, set_parent, Body, BodyKind, Collider3D, KeepTransform, SceneCommand,
    UpdateEntityArgs,
};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::json;

const FIXED_DT: f32 = 1.0 / 60.0;

fn app(component: Option<&str>, interpolation: bool) -> App {
    let scripts = component.map_or_else(
        || json!([]),
        |component| json!([{ "component": component, "props": {} }]),
    );
    let scene = json!({
        "version": 7,
        "entities": [
            {
                "name": "Crate",
                "transform3d": {
                    "position": [0, 4, 0],
                    "rotation": [0, 0, 0, 1],
                    "scale": [1, 2, 1]
                },
                "body": { "kind": "dynamic" },
                "collider3d": {},
                "mesh3d": {
                    "shape": "cube",
                    "material": {
                        "albedo": { "r": 0.25, "g": 0.36, "b": 0.43, "a": 1.0 },
                        "metallic": 0.15,
                        "roughness": 0.5,
                        "emissive": { "r": 0, "g": 0, "b": 0, "a": 1 },
                        "emissive_strength": 0
                    },
                    "visible": true
                },
                "scripts": scripts
            },
            {
                "name": "Witness",
                "transform3d": {
                    "position": [0, 0, 0],
                    "rotation": [0, 0, 0, 1],
                    "scale": [1, 1, 1]
                }
            }
        ]
    });
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_interpolation/scripts/index.ts");
    let settings = if interpolation {
        ""
    } else {
        "[physics]\ninterpolation = false\n"
    };
    LoadedProject::from_sources(
        &format!("[project]\nname = 'Interpolation'\n{settings}"),
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(path),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn entity(app: &App, name: &str) -> Entity {
    app.world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .unwrap()
        .0
}

fn position(app: &App, name: &str) -> Vec3 {
    app.world
        .get_component::<Transform3D>(entity(app, name))
        .unwrap()
        .position
}

fn render_position(app: &App) -> Vec3 {
    FrameDesc::extract(&app.world).meshes[0]
        .transform
        .w_axis
        .truncate()
}

fn assert_no_script_error(app: &App) {
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
}

#[test]
fn the_render_pose_blends_but_the_world_pose_remains_exact() {
    let mut app = app(None, true);
    app.tick(FIXED_DT);
    let current = position(&app, "Crate");
    assert!(current.y < 4.0);
    assert_eq!(render_position(&app), Vec3::new(0.0, 4.0, 0.0));
    app.tick(FIXED_DT / 2.0);
    assert_eq!(position(&app, "Crate"), current);
    assert_eq!(
        render_position(&app),
        Vec3::new(0.0, 4.0, 0.0).lerp(current, 0.5)
    );
    #[cfg(feature = "live_tools")]
    {
        let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(env!("CARGO_MANIFEST_DIR")));
        let snapshot = rpc.dispatch(&mut app, "scene.list", json!({})).unwrap();
        let crate_snapshot = snapshot["entities"]
            .as_array()
            .unwrap()
            .iter()
            .find(|value| value["name"] == "Crate")
            .unwrap();
        let rpc_position: Vec3 =
            serde_json::from_value(crate_snapshot["transform3d"]["position"].clone()).unwrap();
        assert_eq!(rpc_position, current);
        assert_ne!(rpc_position, render_position(&app));
    }
    assert_eq!(
        FrameDesc::extract(&app.world).meshes[0]
            .transform
            .y_axis
            .truncate()
            .length(),
        2.0
    );
}

#[test]
fn a_script_reads_the_same_interpolated_position_as_the_renderer() {
    let mut app = app(Some("InterpolationProbe"), true);
    app.tick(FIXED_DT);
    app.tick(FIXED_DT / 2.0);
    assert_no_script_error(&app);
    let witness = position(&app, "Witness");
    assert_eq!(witness.x, render_position(&app).y);
    assert_eq!(witness.y, position(&app, "Crate").y);
    assert_eq!(witness.z, 0.5);
}

#[test]
fn a_teleport_and_reset_does_not_blend_from_the_old_pose() {
    let mut app = app(Some("TeleportProbe"), true);
    app.tick(FIXED_DT);
    app.tick(FIXED_DT / 2.0);
    assert_no_script_error(&app);
    assert_eq!(position(&app, "Crate").y, 20.0);
    assert_eq!(render_position(&app).y, 20.0);
    assert_eq!(position(&app, "Witness").x, 20.0);
}

#[test]
fn an_rpc_pose_change_resets_interpolation_before_the_next_fixed_step() {
    let mut app = app(None, true);
    app.tick(FIXED_DT);
    let id = entity(&app, "Crate").to_u64();
    let args: UpdateEntityArgs = serde_json::from_value(json!({"id": id, "y": 9})).unwrap();
    apply_scene_command(&mut app.world, SceneCommand::UpdateEntity(args)).unwrap();
    app.tick(FIXED_DT / 2.0);
    assert_eq!(position(&app, "Crate").y, 9.0);
    assert_eq!(render_position(&app).y, 9.0);
}

#[test]
fn a_project_can_turn_interpolation_off() {
    let mut app = app(Some("InterpolationProbe"), false);
    app.tick(FIXED_DT);
    app.tick(FIXED_DT / 2.0);
    assert_no_script_error(&app);
    let current = position(&app, "Crate");
    assert_eq!(render_position(&app), current);
    assert_eq!(position(&app, "Witness").x, current.y);
}

#[test]
fn a_falling_body_has_no_lateral_render_drift_at_a_fractional_step() {
    let mut app = app(Some("SideProbe"), true);
    let crate_id = entity(&app, "Crate");
    let x = 0.123_456_7;
    app.world
        .get_component_mut::<Transform3D>(crate_id)
        .unwrap()
        .position
        .x = x;
    app.tick(FIXED_DT);
    app.tick(FIXED_DT / 5.0);
    assert_no_script_error(&app);
    assert_eq!(render_position(&app).x, x);
    assert_eq!(position(&app, "Witness"), render_position(&app));
}

#[test]
fn a_144_hz_display_moves_the_render_pose_between_fixed_steps() {
    let mut app = app(None, true);
    let mut last_world = position(&app, "Crate");
    let mut last_render = render_position(&app);
    let mut held_world_frames = 0;
    for frame in 0..100 {
        app.tick(1.0 / 144.0);
        let current = position(&app, "Crate");
        let shown = render_position(&app);
        if frame >= 3 {
            assert!(shown.y < last_render.y);
            if current == last_world {
                held_world_frames += 1;
            }
        }
        assert!(shown.y >= current.y);
        last_world = current;
        last_render = shown;
    }
    assert!(held_world_frames > 30);
}

#[test]
fn a_mesh_child_of_a_falling_body_follows_its_render_pose() {
    use phi_scene::{
        set_parent, world_transform_3d, KeepTransform, Material3D, Mesh3D, MeshShape3D,
    };

    let mut app = app(None, true);
    let body = entity(&app, "Crate");
    let child = app.world.spawn();
    app.world
        .insert_component(child, Transform3D::from_xyz(2.0, 0.0, 0.0));
    app.world.insert_component(
        child,
        Mesh3D::new(MeshShape3D::Sphere, Material3D::default()),
    );
    set_parent(&mut app.world, child, Some(body), KeepTransform::Local).unwrap();

    app.tick(FIXED_DT);
    let body_position = position(&app, "Crate");
    app.tick(FIXED_DT / 2.0);

    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    let rendered_child = frame
        .meshes
        .iter()
        .find(|mesh| mesh.mesh == phi_scene::MeshSource3D::Shape(MeshShape3D::Sphere))
        .unwrap();
    let expected = Vec3::new(2.0, 4.0, 0.0).lerp(body_position + Vec3::X * 2.0, 0.5);
    assert_eq!(rendered_child.transform.w_axis.truncate(), expected);
    assert_eq!(
        Vec3::from(world_transform_3d(&app.world, child).unwrap().0.translation),
        body_position + Vec3::X * 2.0
    );
}

#[test]
fn a_kinematic_first_step_blends_from_the_initial_pose() {
    let mut app = app(Some("SideProbe"), true);
    let crate_id = entity(&app, "Crate");
    app.world.get_component_mut::<Body>(crate_id).unwrap().kind = BodyKind::Kinematic;
    app.world
        .get_component_mut::<Transform3D>(crate_id)
        .unwrap()
        .position = Vec3::new(0.01, 0.01, 0.0);
    app.add_system(Stage::FixedUpdate, move |world| {
        world
            .get_component_mut::<Transform3D>(crate_id)
            .unwrap()
            .position
            .y = 0.02;
    });
    app.tick(FIXED_DT);
    assert_eq!(position(&app, "Crate").y, 0.02);
    assert_eq!(render_position(&app).y, 0.01);
    app.tick(FIXED_DT * 0.09);
    assert_no_script_error(&app);
    assert_eq!(position(&app, "Witness"), render_position(&app));
    assert_eq!(render_position(&app).x, 0.01);
    assert!((0.0108..0.011).contains(&render_position(&app).y));
}

#[test]
fn interpolation_eligibility_matches_root_physics_bodies() {
    let mut app = app(Some("EligibilityProbe"), true);
    let parent = entity(&app, "Crate");
    let child = app.world.spawn();
    app.world.insert_component(child, Name("Child".to_owned()));
    app.world.insert_component(child, Transform3D::default());
    app.world.insert_component(
        child,
        Body {
            kind: BodyKind::Kinematic,
            ..Body::default()
        },
    );
    app.world.insert_component(child, Collider3D::default());
    set_parent(&mut app.world, child, Some(parent), KeepTransform::Local).unwrap();

    let implicit = app.world.spawn();
    app.world
        .insert_component(implicit, Name("Implicit".to_owned()));
    app.world.insert_component(
        implicit,
        Body {
            kind: BodyKind::Kinematic,
            ..Body::default()
        },
    );
    app.world.insert_component(implicit, Collider3D::default());
    app.tick(FIXED_DT);
    assert_no_script_error(&app);
}

#[test]
fn disabled_interpolation_reads_a_frame_move_without_a_fixed_step() {
    let mut app = app(Some("DisabledMoveProbe"), false);
    let crate_id = entity(&app, "Crate");
    app.world.get_component_mut::<Body>(crate_id).unwrap().kind = BodyKind::Kinematic;
    app.tick(FIXED_DT);
    app.tick(FIXED_DT / 2.0);
    assert_no_script_error(&app);
    assert_eq!(position(&app, "Crate").y, 9.0);
    assert_eq!(render_position(&app).y, 9.0);
    assert_eq!(position(&app, "Witness").x, 9.0);
}

#[cfg(feature = "live_tools")]
#[test]
fn disabled_interpolation_follows_rpc_teleports_between_fixed_steps() {
    for kind in [BodyKind::Dynamic, BodyKind::Kinematic] {
        let mut app = app(Some("InterpolationProbe"), false);
        let crate_id = entity(&app, "Crate");
        app.world.get_component_mut::<Body>(crate_id).unwrap().kind = kind;
        app.tick(FIXED_DT);
        let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(env!("CARGO_MANIFEST_DIR")));
        rpc.dispatch(
            &mut app,
            "scene.update",
            json!({"id": crate_id.to_u64(), "y": 9}),
        )
        .unwrap();
        app.tick(FIXED_DT / 2.0);
        assert_no_script_error(&app);
        assert_eq!(position(&app, "Crate").y, 9.0);
        assert_eq!(render_position(&app).y, 9.0);
        assert_eq!(position(&app, "Witness").x, 9.0, "{kind:?}");
    }
}
