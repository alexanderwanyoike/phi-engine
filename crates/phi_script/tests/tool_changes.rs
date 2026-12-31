//! Tests how the scripts see changes that other tools make to the Rust world.

use std::path::Path;

use phi_core::{App, Color, Entity, Name, Tag, Transform2D, Vec2};
use phi_input::InputPlugin;
use phi_scene::{
    Body, BodyKind, CharacterBody, Collider2D, Collider3D, ColliderShape2D, Material3D, Mesh3D,
    MeshShape3D, PointLight, ScenePlugin, ScriptAttachment, ScriptComponents, Sprite2D,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[path = "tool_changes/failed_steps.rs"]
mod failed_steps;
#[path = "tool_changes/parent_changes.rs"]
mod parent_changes;

fn start() -> App {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tool_changes/index.ts"),
        )));
    app
}

fn add_scripted(app: &mut App, component: &str) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_string(),
            props: serde_json::Map::new(),
        }]),
    );
    entity
}

fn run(app: &mut App) {
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(last_error(app), None);
}

fn last_error(app: &App) -> Option<&str> {
    app.world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
}

fn transform(app: &mut App, entity: Entity) -> &mut Transform2D {
    app.world.get_component_mut::<Transform2D>(entity).unwrap()
}

fn x(app: &App, entity: Entity) -> f32 {
    app.world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
        .x
}

fn set_x(app: &mut App, entity: Entity, x: f32) {
    app.world
        .get_component_mut::<Transform2D>(entity)
        .unwrap()
        .position
        .x = x;
}

#[test]
fn a_script_sets_its_old_value_again_after_a_tool_change() {
    let mut app = start();
    let kept = add_scripted(&mut app, "KeepAtZero");
    run(&mut app);

    set_x(&mut app, kept, 3.0);
    run(&mut app);

    assert_eq!(x(&app, kept), 0.0);
}

#[test]
fn scripts_see_a_tool_change_by_the_next_phase() {
    let mut app = start();
    let reporter = add_scripted(&mut app, "TargetReporter");
    let target = app.world.spawn();
    app.world
        .insert_component(target, Tag("target".to_string()));
    app.world.insert_component(target, Transform2D::default());
    run(&mut app);

    set_x(&mut app, target, 3.0);
    run(&mut app);

    assert_eq!(x(&app, reporter), 3.0);
}

#[test]
fn a_tool_change_and_a_script_change_to_other_fields_both_stay() {
    let mut app = start();
    let entity = add_scripted(&mut app, "SetYToSeven");
    run(&mut app);

    set_x(&mut app, entity, 3.0);
    run(&mut app);

    let position = app
        .world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position;
    assert_eq!((position.x, position.y), (3.0, 7.0));
}

#[test]
fn a_failed_step_keeps_the_script_change_that_rust_does_not_have() {
    let mut app = start();
    let entity = add_scripted(&mut app, "ThrowOnSignal");
    run(&mut app);
    transform(&mut app, entity).z = 1.0;
    app.step_frames(1, 1.0 / 60.0);
    assert!(last_error(&app).is_some(), "the script step did not fail");

    set_x(&mut app, entity, 3.0);
    // The runtime keeps the last error after later steps succeed.
    app.step_frames(2, 1.0 / 60.0);

    assert_eq!(x(&app, entity), 5.0);
}

#[test]
fn scripts_see_a_tool_change_to_an_entity_that_they_spawned() {
    let mut app = start();
    let follower = add_scripted(&mut app, "SpawnFollower");
    run(&mut app);
    let spawned = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "spawned")
        .map(|(entity, _)| entity)
        .unwrap();

    set_x(&mut app, spawned, 4.0);
    run(&mut app);

    assert_eq!(
        app.world.get_component::<Transform2D>(follower).unwrap().z,
        4.0
    );
}

#[test]
fn a_tool_that_removes_a_transform_keeps_its_other_changes() {
    let mut app = start();
    let entity = add_scripted(&mut app, "Idle");
    app.world.insert_component(entity, Sprite2D::default());
    run(&mut app);

    let red = Color::rgb(1.0, 0.0, 0.0);
    app.world
        .get_component_mut::<Sprite2D>(entity)
        .unwrap()
        .color = red;
    app.world.remove_component::<Transform2D>(entity);
    run(&mut app);

    assert_eq!(
        app.world.get_component::<Sprite2D>(entity).unwrap().color,
        red
    );
}

#[test]
fn a_failed_sprite_change_does_not_undo_a_tool_move() {
    let mut app = start();
    let entity = add_scripted(&mut app, "RecolourAndThrowOnSignal");
    app.world.insert_component(entity, Sprite2D::default());
    run(&mut app);
    transform(&mut app, entity).z = 1.0;
    app.step_frames(1, 1.0 / 60.0);
    assert!(last_error(&app).is_some(), "the script step did not fail");

    set_x(&mut app, entity, 3.0);
    app.step_frames(2, 1.0 / 60.0);

    assert_eq!(x(&app, entity), 3.0);
    assert_eq!(
        app.world.get_component::<Sprite2D>(entity).unwrap().color,
        Color::rgb(0.0, 0.0, 0.0)
    );
}

#[test]
fn a_sprite_change_from_a_failed_flush_does_not_undo_a_tool_move() {
    let mut app = start();
    let recoloured = add_scripted(&mut app, "RecolourOnSignal");
    app.world.insert_component(recoloured, Sprite2D::default());
    let breaker = add_scripted(&mut app, "BreakComparisonOnSignal");
    app.world.insert_component(breaker, Sprite2D::default());
    run(&mut app);
    transform(&mut app, recoloured).z = 1.0;
    transform(&mut app, breaker).z = 1.0;
    app.step_frames(1, 1.0 / 60.0);
    assert!(last_error(&app).is_some(), "the flush did not fail");

    set_x(&mut app, recoloured, 3.0);
    app.step_frames(2, 1.0 / 60.0);

    assert_eq!(x(&app, recoloured), 3.0);
    assert_eq!(
        app.world
            .get_component::<Sprite2D>(recoloured)
            .unwrap()
            .color,
        Color::rgb(0.0, 0.0, 0.0)
    );
}

#[test]
fn a_script_move_from_a_failed_comparison_stays_after_a_tool_move() {
    let mut app = start();
    let entity = add_scripted(&mut app, "MoveAndBreakOnSignal");
    app.world.insert_component(entity, Sprite2D::default());
    run(&mut app);
    transform(&mut app, entity).z = 1.0;
    app.step_frames(1, 1.0 / 60.0);
    assert!(last_error(&app).is_some(), "the comparison did not fail");

    set_x(&mut app, entity, 3.0);
    app.step_frames(2, 1.0 / 60.0);

    assert_eq!(x(&app, entity), 5.0);
}

#[test]
fn a_tool_move_stays_when_a_comparison_fails_on_other_values() {
    let mut app = start();
    let entity = add_scripted(&mut app, "BreakComparisonOnSignal");
    app.world.insert_component(entity, Sprite2D::default());
    run(&mut app);
    transform(&mut app, entity).z = 1.0;
    app.step_frames(1, 1.0 / 60.0);
    assert!(last_error(&app).is_some(), "the comparison did not fail");

    set_x(&mut app, entity, 3.0);
    app.step_frames(2, 1.0 / 60.0);

    assert_eq!(x(&app, entity), 3.0);
}

fn light() -> PointLight {
    PointLight {
        color: Color::WHITE,
        intensity: 1.0,
        radius: 10.0,
        shadows: false,
        shadow_depth_bias: 0.0,
        shadow_normal_bias: 0.0,
        shadow_caster_layers: phi_scene::LayerMask::ALL,
    }
}

fn set_sprite_red(app: &mut App, entity: Entity, red: f32) {
    app.world
        .get_component_mut::<Sprite2D>(entity)
        .unwrap()
        .color = Color::rgb(red, 0.0, 0.0);
}

fn sprite_color(app: &App, entity: Entity) -> Color {
    app.world.get_component::<Sprite2D>(entity).unwrap().color
}

#[test]
fn a_kept_sprite_reference_sees_a_tool_colour() {
    let mut app = start();
    let entity = add_scripted(&mut app, "SpriteReporter");
    app.world.insert_component(entity, Sprite2D::default());
    run(&mut app);

    set_sprite_red(&mut app, entity, 0.5);
    run(&mut app);

    assert_eq!(x(&app, entity), 0.5);
}

#[test]
fn a_script_sets_its_old_sprite_colour_again_after_a_tool_change() {
    let mut app = start();
    let entity = add_scripted(&mut app, "KeepSpriteWhite");
    app.world.insert_component(entity, Sprite2D::default());
    run(&mut app);

    app.world
        .get_component_mut::<Sprite2D>(entity)
        .unwrap()
        .color = Color::rgb(1.0, 0.0, 0.0);
    run(&mut app);

    assert_eq!(sprite_color(&app, entity), Color::WHITE);
}

#[test]
fn scripts_see_that_a_tool_removed_a_light() {
    let mut app = start();
    let entity = add_scripted(&mut app, "LightReporter");
    app.world.insert_component(entity, light());
    run(&mut app);
    assert_eq!(x(&app, entity), 1.0);

    app.world.remove_component::<PointLight>(entity);
    run(&mut app);

    assert_eq!(x(&app, entity), -1.0);
}

#[test]
fn a_tool_light_change_and_a_script_sprite_change_both_stay() {
    let mut app = start();
    let entity = add_scripted(&mut app, "RecolourOnSignal");
    app.world.insert_component(entity, Sprite2D::default());
    app.world.insert_component(entity, light());
    run(&mut app);

    transform(&mut app, entity).z = 1.0;
    app.world
        .get_component_mut::<PointLight>(entity)
        .unwrap()
        .intensity = 5.0;
    run(&mut app);

    assert_eq!(sprite_color(&app, entity), Color::BLACK);
    assert_eq!(
        app.world
            .get_component::<PointLight>(entity)
            .unwrap()
            .intensity,
        5.0
    );
}

#[test]
fn scripts_see_a_mesh_that_a_tool_adds() {
    let mut app = start();
    let entity = add_scripted(&mut app, "MeshReporter");
    run(&mut app);
    assert_eq!(x(&app, entity), -1.0);

    app.world.insert_component(
        entity,
        Mesh3D::new(MeshShape3D::Cube, Material3D::default()),
    );
    run(&mut app);

    assert_eq!(x(&app, entity), 1.0);
}

#[test]
fn a_light_value_that_scripts_refuse_does_not_stop_the_script_phases() {
    let mut app = start();
    let entity = add_scripted(&mut app, "SpriteAndBiasReporter");
    app.world.insert_component(entity, Sprite2D::default());
    app.world.insert_component(entity, light());
    run(&mut app);

    // JSON has no infinity, so the scripts get null, which a PointLight refuses.
    app.world
        .get_component_mut::<PointLight>(entity)
        .unwrap()
        .shadow_depth_bias = f32::INFINITY;
    set_sprite_red(&mut app, entity, 0.5);
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(x(&app, entity), 0.5);
    let bias = app
        .world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
        .y;
    assert_eq!(bias, 0.0, "the script keeps its light");
    assert!(last_error(&app).is_some_and(|error| error.contains("keeps its script point_light")));

    set_sprite_red(&mut app, entity, 0.25);
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(x(&app, entity), 0.25);
}

#[test]
fn a_kept_body_reference_sees_a_tool_change_to_the_body_kind() {
    let mut app = start();
    let entity = add_scripted(&mut app, "BodyReporter");
    app.world.insert_component(entity, Body::default());
    app.world.insert_component(entity, Collider2D::default());
    run(&mut app);
    assert_eq!(x(&app, entity), 0.0);

    app.world.get_component_mut::<Body>(entity).unwrap().kind = BodyKind::Dynamic;
    run(&mut app);

    assert_eq!(x(&app, entity), 1.0);
}

#[test]
fn scripts_see_a_tool_change_to_a_collider_size() {
    let mut app = start();
    let entity = add_scripted(&mut app, "ColliderReporter");
    app.world.insert_component(
        entity,
        Collider2D {
            shape: ColliderShape2D::Rectangle {
                half_extents: Vec2::splat(0.5),
            },
            ..Default::default()
        },
    );
    run(&mut app);
    assert_eq!(x(&app, entity), 0.5);

    app.world
        .get_component_mut::<Collider2D>(entity)
        .unwrap()
        .shape = ColliderShape2D::Rectangle {
        half_extents: Vec2::new(2.0, 1.0),
    };
    run(&mut app);

    assert_eq!(x(&app, entity), 2.0);
}

#[test]
fn scripts_see_that_a_tool_removed_a_collider() {
    let mut app = start();
    let entity = add_scripted(&mut app, "ColliderReporter");
    app.world.insert_component(entity, Collider2D::default());
    run(&mut app);

    app.world.remove_component::<Collider2D>(entity);
    run(&mut app);

    assert_eq!(x(&app, entity), -1.0);
}

#[test]
fn scripts_get_a_2d_character_body_when_a_tool_swaps_the_collider_to_2d() {
    let mut app = start();
    let entity = add_scripted(&mut app, "CharacterReporter");
    app.world.insert_component(entity, Collider3D::default());
    app.world.insert_component(entity, CharacterBody::default());
    run(&mut app);
    assert_eq!(x(&app, entity), 3.0);

    app.world.remove_component::<Collider3D>(entity);
    app.world.insert_component(entity, Collider2D::default());
    run(&mut app);

    assert_eq!(x(&app, entity), 2.0);
}

#[test]
fn a_new_entity_with_a_refused_light_value_does_not_stop_the_script_phases() {
    let mut app = start();
    let scripted = add_scripted(&mut app, "SetYToSeven");
    run(&mut app);

    let lamp = app.world.spawn();
    app.world.insert_component(lamp, Transform2D::default());
    // JSON has no infinity, so the scripts get null, which a PointLight refuses.
    app.world.insert_component(
        lamp,
        PointLight {
            shadow_depth_bias: f32::INFINITY,
            ..light()
        },
    );
    app.step_frames(2, 1.0 / 60.0);
    transform(&mut app, scripted).position.y = 0.0;
    app.step_frames(2, 1.0 / 60.0);

    let y = app
        .world
        .get_component::<Transform2D>(scripted)
        .unwrap()
        .position
        .y;
    assert_eq!(y, 7.0, "the other scripts still run");
    assert!(
        last_error(&app).is_some_and(|error| error.contains("has no point_light in the scripts"))
    );
}
