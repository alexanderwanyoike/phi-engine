//! Tests that a moving 2D body has a smooth place between the fixed steps, for the picture and
//! for the scripts.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Entity, Name, Stage, Transform2D, Vec2};
use phi_engine::LoadedProject;
use phi_render::FrameDesc;
#[cfg(feature = "live_tools")]
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{
    set_parent, world_transform_2d, Body, BodyKind, Collider2D, KeepTransform, Sprite2D,
};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const FIXED_DT: f32 = 1.0 / 60.0;
const START: Vec2 = Vec2::new(0.0, 4.0);

fn transform(position: [f32; 2], scale: [f32; 2]) -> Value {
    json!({ "position": position, "rotation": 0, "scale": scale, "z": 0 })
}

/// A crate that falls from `START`. The probes write what they read to `Witness`.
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
                "transform2d": transform(START.to_array(), [1.0, 2.0]),
                "body": { "kind": "dynamic" },
                "collider2d": {},
                "sprite2d": {
                    "color": { "r": 1, "g": 1, "b": 1, "a": 1 },
                    "emissive": 0,
                    "shape": "quad",
                    "visible": true
                },
                "scripts": scripts
            },
            { "name": "Witness", "transform2d": transform([0.0, 0.0], [1.0, 1.0]) }
        ]
    });
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_interpolation_2d/scripts/index.ts");
    let manifest =
        format!("[project]\nname = 'Interpolation'\n[physics]\ninterpolation = {interpolation}\n");
    LoadedProject::from_sources(
        &manifest,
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
    let names = app.world.query::<Name>();
    names.iter().find(|(_, found)| found.0 == name).unwrap().0
}

fn position(app: &App) -> Vec2 {
    let body = entity(app, "Crate");
    app.world
        .get_component::<Transform2D>(body)
        .unwrap()
        .position
}

fn witness(app: &App) -> Transform2D {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    *app.world.get_component(entity(app, "Witness")).unwrap()
}

fn edit_crate(app: &mut App, edit: impl FnOnce(&mut Transform2D)) {
    let body = entity(app, "Crate");
    edit(app.world.get_component_mut(body).unwrap());
}

fn set_kind(app: &mut App, kind: BodyKind) {
    let body = entity(app, "Crate");
    app.world.get_component_mut::<Body>(body).unwrap().kind = kind;
}

/// The place of the first sprite in the picture.
fn shown_position(app: &App) -> Vec2 {
    FrameDesc::extract(&app.world).sprites[0].transform.position
}

#[test]
fn the_picture_blends_but_the_place_of_the_body_stays_exact() {
    let mut app = app(None, true);
    app.tick(FIXED_DT);
    let current = position(&app);
    assert!(current.y < START.y);
    assert_eq!(shown_position(&app), START);
    app.tick(FIXED_DT / 2.0);
    assert_eq!(position(&app), current);
    assert_eq!(shown_position(&app), START.lerp(current, 0.5));
    let sprite = &FrameDesc::extract(&app.world).sprites[0];
    assert_eq!(sprite.transform.scale, Vec2::new(1.0, 2.0));
}

#[test]
fn a_script_reads_the_place_in_the_picture() {
    let mut app = app(Some("ShownPlace"), true);
    edit_crate(&mut app, |transform| transform.position.x = 0.123_456_7);
    app.tick(FIXED_DT);
    app.tick(FIXED_DT / 2.0);
    let read = witness(&app);
    assert_eq!(read.position, shown_position(&app));
    assert_ne!(read.position.y, position(&app).y);
    assert_eq!(read.position.x, 0.123_456_7);
    assert_eq!(read.z, 0.5);
}

#[test]
fn a_teleport_with_a_reset_does_not_blend_from_the_old_place() {
    let mut app = app(Some("TeleportAndReset"), true);
    app.tick(FIXED_DT);
    app.tick(FIXED_DT / 2.0);
    assert_eq!(witness(&app).position.y, 20.0);
    assert_eq!(position(&app).y, 20.0);
    assert_eq!(shown_position(&app).y, 20.0);
}

#[test]
fn a_project_can_turn_the_2d_interpolation_off() {
    let mut app = app(Some("ShownPlace"), false);
    app.tick(FIXED_DT);
    app.tick(FIXED_DT / 2.0);
    let current = position(&app);
    assert_eq!(shown_position(&app), current);
    assert_eq!(witness(&app).position, current);
}

#[test]
fn a_144_hz_display_moves_the_sprite_between_the_fixed_steps() {
    let mut app = app(None, true);
    let mut last = position(&app);
    let mut last_shown = shown_position(&app);
    let mut held_frames = 0;
    for frame in 0..100 {
        app.tick(1.0 / 144.0);
        let current = position(&app);
        let shown = shown_position(&app);
        if frame >= 3 {
            assert!(shown.y < last_shown.y);
            held_frames += i32::from(current == last);
        }
        assert!(shown.y >= current.y);
        last = current;
        last_shown = shown;
    }
    assert!(held_frames > 30);
}

#[test]
fn a_child_sprite_of_a_falling_body_follows_the_picture() {
    let mut app = app(None, true);
    let body = entity(&app, "Crate");
    let child = app.world.spawn();
    let offset = Vec2::new(2.0, 0.0);
    app.world
        .insert_component(child, Transform2D::from_xy(offset.x, offset.y));
    app.world.insert_component(child, Sprite2D::default());
    set_parent(&mut app.world, child, Some(body), KeepTransform::Local).unwrap();
    app.tick(FIXED_DT);
    let current = position(&app);
    app.tick(FIXED_DT / 2.0);

    let frame = FrameDesc::extract(&app.world);
    let sprite = frame.sprites.iter().find(|s| s.entity == Some(child));
    let expected = (START + offset).lerp(current + offset, 0.5);
    assert_eq!(sprite.unwrap().transform.position, expected);
    let now = world_transform_2d(&app.world, child).unwrap();
    assert_eq!(now.affine.translation, current + offset);
}

#[test]
fn a_kinematic_2d_body_blends_from_its_first_place() {
    let mut app = app(Some("ShownPlace"), true);
    set_kind(&mut app, BodyKind::Kinematic);
    edit_crate(&mut app, |transform| {
        transform.position = Vec2::new(0.01, 0.01)
    });
    let body = entity(&app, "Crate");
    app.add_system(Stage::FixedUpdate, move |world| {
        let transform = world.get_component_mut::<Transform2D>(body).unwrap();
        transform.position.y = 0.02;
    });
    app.tick(FIXED_DT);
    assert_eq!(position(&app).y, 0.02);
    assert_eq!(shown_position(&app).y, 0.01);
    app.tick(FIXED_DT * 0.09);
    let shown = shown_position(&app);
    assert_eq!(witness(&app).position, shown);
    assert_eq!(shown.x, 0.01);
    assert!((0.0108..0.011).contains(&shown.y));
}

#[test]
fn only_a_moving_root_2d_body_has_a_place_between_the_steps() {
    let mut app = app(Some("WhichBodies"), true);
    let body = app.world.spawn();
    app.world
        .insert_component(body, Name("ColliderOnly".to_owned()));
    let kinematic = Body {
        kind: BodyKind::Kinematic,
        ..Body::default()
    };
    app.world.insert_component(body, kinematic);
    app.world.insert_component(body, Collider2D::default());
    app.tick(FIXED_DT);
    assert_eq!(witness(&app).z, 1.0, "the script made all its checks");
}

#[test]
fn a_reset_on_an_entity_that_leaves_at_the_end_of_the_phase_gives_no_error() {
    let mut app = app(Some("ResetBeforeLateRemoval"), true);
    app.tick(FIXED_DT);
    assert_eq!(witness(&app).z, 1.0);
}

#[test]
fn with_no_interpolation_a_script_reads_its_move_in_the_same_frame() {
    let mut app = app(Some("MoveInOneFrame"), false);
    set_kind(&mut app, BodyKind::Kinematic);
    app.tick(FIXED_DT);
    app.tick(FIXED_DT / 2.0);
    assert_eq!(witness(&app).position.y, 9.0);
    assert_eq!(position(&app).y, 9.0);
    assert_eq!(shown_position(&app).y, 9.0);
}

#[cfg(feature = "live_tools")]
#[test]
fn a_tool_moves_a_2d_body_at_once_also_between_the_fixed_steps() {
    for interpolation in [true, false] {
        for kind in [BodyKind::Dynamic, BodyKind::Kinematic] {
            let mut app = app(Some("ShownPlace"), interpolation);
            set_kind(&mut app, kind);
            app.tick(FIXED_DT);
            let mut rpc =
                RpcDispatcher::new(64, 64, ProjectFolder::new(env!("CARGO_MANIFEST_DIR")));
            let id = entity(&app, "Crate").to_u64();
            rpc.dispatch(&mut app, "scene.update", json!({ "id": id, "y": 9 }))
                .unwrap();
            app.tick(FIXED_DT / 2.0);
            let case = format!("{kind:?}, interpolation {interpolation}");
            assert_eq!(position(&app).y, 9.0, "{case}");
            assert_eq!(shown_position(&app).y, 9.0, "{case}");
            assert_eq!(witness(&app).position.y, 9.0, "{case}");
        }
    }
}
