//! Tests how entities move between the Rust world and the scripts.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Color, Entity, Name, Tag, Transform2D, Transform3D, Vec2};
use phi_input::InputPlugin;
use phi_scene::{
    set_parent, Body, BodyKind, CharacterBody, Collider2D, Collider3D, ColliderShape2D,
    ColliderShape3D, Image, ImageFilter, ImageLoader, KeepTransform, Material3D, Mesh3D,
    MeshShape3D, NotShadowCaster, NotShadowReceiver, PointLight, ScenePlugin, ScriptAttachment,
    ScriptComponents, Shape2D, SpotLight, Sprite2D,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn start() -> (App, Entity) {
    start_with("item_counter", "ItemCounter")
}

#[test]
fn scripts_add_and_remove_shadow_markers() {
    let (mut app, entity) = start_with("shadow_markers", "ShadowMarkerExample");
    app.step_frames(1, 1.0 / 60.0);
    expect_no_error(&app);
    assert!(app
        .world
        .get_component::<NotShadowReceiver>(entity)
        .is_some());
    let casters = app.world.query::<NotShadowCaster>();
    assert_eq!(casters.len(), 1);
    assert_ne!(casters[0].0, entity);

    app.step_frames(1, 1.0 / 60.0);
    expect_no_error(&app);
    assert!(app
        .world
        .get_component::<NotShadowReceiver>(entity)
        .is_none());
    assert_eq!(app.world.query::<NotShadowCaster>().len(), 1);
}

#[test]
fn scripts_read_and_change_point_light_shadow_settings() {
    let (mut app, entity) = start_with("point_light_shadows", "PointShadowExample");
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        PointLight {
            shadows: true,
            ..PointLight::new(Color::WHITE, 12.0, 8.0)
        },
    );
    app.step_frames(1, 1.0 / 60.0);
    expect_no_error(&app);
    let lights = app.world.query::<PointLight>();
    assert_eq!(lights.len(), 2);
    let current = app.world.get_component::<PointLight>(entity).unwrap();
    assert_eq!(current.shadow_depth_bias, 0.25);
    assert_eq!(current.shadow_normal_bias, 0.5);
    let spawned = lights.iter().find(|(id, _)| *id != entity).unwrap().1;
    assert!(spawned.shadows);
    assert_eq!(spawned.shadow_depth_bias, 0.08);
    app.step_frames(1, 1.0 / 60.0);
    assert!(
        !app.world
            .get_component::<PointLight>(entity)
            .unwrap()
            .shadows
    );
    expect_no_error(&app);
}

/// Starts the scripts in a fixture folder, with the component on one entity.
fn start_with(fixture: &str, component: &str) -> (App, Entity) {
    start_with_file(&fixture_file(fixture), component)
}

fn fixture_file(fixture: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture)
        .join("index.ts")
}

fn start_with_file(entry_file: &Path, component: &str) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            entry_file.to_path_buf(),
        )));

    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(entity, script(component));
    (app, entity)
}

fn script(component: &str) -> ScriptComponents {
    ScriptComponents(vec![ScriptAttachment {
        component: component.to_string(),
        props: serde_json::Map::new(),
    }])
}

fn add_item(app: &mut App) -> Entity {
    let item = app.world.spawn();
    app.world.insert_component(item, Tag("item".to_string()));
    app.world.insert_component(item, Transform2D::default());
    item
}

fn run(app: &mut App) {
    app.step_frames(2, 1.0 / 60.0);
    expect_no_error(app);
}

fn last_error(app: &App) -> Option<&str> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.last_error()
}

fn expect_no_error(app: &App) {
    assert_eq!(last_error(app), None);
}

fn expect_error(app: &App) {
    assert!(last_error(app).is_some(), "the script step did not fail");
}

fn position(app: &App, entity: Entity) -> Vec2 {
    app.world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
}

fn set_x(app: &mut App, entity: Entity, x: f32) {
    app.world
        .get_component_mut::<Transform2D>(entity)
        .unwrap()
        .position
        .x = x;
}

#[test]
fn a_script_destroys_its_entity_once() {
    let (mut app, counter) = start_with("self_destroyer", "DestroyCounter");
    let destroyed = app.world.spawn();
    app.world
        .insert_component(destroyed, Transform2D::default());
    app.world
        .insert_component(destroyed, script("SelfDestroyer"));
    app.step_frames(3, 1.0 / 60.0);
    expect_no_error(&app);

    assert!(!app.world.is_alive(destroyed));
    assert_eq!(position(&app, counter).x, 1.0);
}

#[test]
fn scripts_keep_a_change_from_another_tool() {
    let (mut app, _) = start();
    let item = add_item(&mut app);
    run(&mut app);

    let moved = Vec2::new(3.0, 4.0);
    app.world
        .get_component_mut::<Transform2D>(item)
        .unwrap()
        .position = moved;
    run(&mut app);

    assert_eq!(position(&app, item), moved);
}

#[test]
fn scripts_find_added_and_removed_entities() {
    let (mut app, counter) = start();
    let first = add_item(&mut app);
    run(&mut app);
    assert_eq!(position(&app, counter).x, 1.0);

    add_item(&mut app);
    run(&mut app);
    assert_eq!(position(&app, counter).x, 2.0);

    app.world.despawn(first);
    run(&mut app);
    assert_eq!(position(&app, counter).x, 1.0);
}

#[test]
fn both_typed_getters_give_live_engine_data_or_null() {
    let (mut app, _) = start_with("engine_data", "EngineDataProbe");
    run(&mut app);
    let (entity, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "engine data")
        .unwrap();

    assert!(!app.world.get_component::<Sprite2D>(entity).unwrap().visible);
    assert!(!app.world.get_component::<Mesh3D>(entity).unwrap().visible);
    assert_eq!(
        app.world
            .get_component::<PointLight>(entity)
            .unwrap()
            .intensity,
        2.0
    );
    assert_eq!(
        app.world.get_component::<SpotLight>(entity).unwrap().range,
        6.0
    );
}

#[test]
fn a_script_that_destroys_an_entity_removes_its_tree() {
    let (mut app, _) = start_with("tree_remover", "TreeRemover");
    let doomed = add_item(&mut app);
    app.world
        .insert_component(doomed, Tag("doomed".to_string()));
    let [child, grandchild] = [add_item(&mut app), add_item(&mut app)];
    set_parent(&mut app.world, child, Some(doomed), KeepTransform::Local).unwrap();
    set_parent(
        &mut app.world,
        grandchild,
        Some(child),
        KeepTransform::Local,
    )
    .unwrap();

    run(&mut app);

    assert!(!app.world.is_alive(doomed));
    assert!(!app.world.is_alive(child) && !app.world.is_alive(grandchild));
}

fn named_entity(app: &App, name: &str) -> Entity {
    app.world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .unwrap()
        .0
}

/// Reads all the fields that scripts can change, in the order that `EntityChanger` changes them.
fn fields(app: &App, entity: Entity) -> Vec<f32> {
    let world = &app.world;
    let t2 = world.get_component::<Transform2D>(entity).unwrap();
    let s = world.get_component::<Sprite2D>(entity).unwrap();
    let t3 = world.get_component::<Transform3D>(entity).unwrap();
    let m = world.get_component::<Mesh3D>(entity).unwrap();
    let light = world.get_component::<PointLight>(entity).unwrap();
    let spot = world.get_component::<SpotLight>(entity).unwrap();

    let mut values = vec![t2.position.x, t2.position.y, t2.rotation];
    values.extend([t2.scale.x, t2.scale.y, t2.z]);
    values.extend(s.color.to_array());
    values.push(s.emissive);
    values.extend(t3.position.to_array());
    values.extend(t3.rotation.to_array());
    values.extend(t3.scale.to_array());
    values.extend(m.material.albedo.to_array());
    values.extend([m.material.metallic, m.material.roughness]);
    values.extend(m.material.emissive.to_array());
    values.push(m.material.emissive_strength);
    values.extend(light.color.to_array());
    values.extend([light.intensity, light.radius]);
    values.extend(spot.color.to_array());
    values.extend([
        spot.intensity,
        spot.range,
        spot.inner_angle,
        spot.outer_angle,
    ]);
    values.push(s.shape.as_u32() as f32);
    values.push(f32::from(s.visible));
    values.push(f32::from(s.image.is_some()));
    values.push(f32::from(s.region.is_some()));
    values.push(f32::from(s.filter == ImageFilter::Pixelated));
    let phi_scene::MeshSource3D::Shape(shape) = m.source else {
        panic!("expected a built-in shape");
    };
    values.push(shape as u8 as f32);
    values.push(f32::from(m.visible));
    values.push(f32::from(spot.shadows));
    let body_entity = named_entity(app, "Body");
    let character2d = named_entity(app, "Character2D");
    let character3d = named_entity(app, "Character3D");
    let body = world.get_component::<Body>(body_entity).unwrap();
    let collider3d = world.get_component::<Collider3D>(body_entity).unwrap();
    let collider2d = world.get_component::<Collider2D>(character2d).unwrap();
    values.extend([
        f32::from(body.kind == BodyKind::Kinematic),
        body.linear_damping,
        body.angular_damping,
        body.gravity_scale,
        f32::from(body.ccd),
        f32::from(body.lock_rotation),
    ]);
    values.extend(collider3d.offset.to_array());
    values.extend([
        collider3d.friction,
        collider3d.restitution,
        collider3d.density,
    ]);
    values.extend([
        f32::from(collider3d.sensor),
        f32::from(collider3d.contact_events),
    ]);
    let (sphere, radius) = match collider3d.shape {
        ColliderShape3D::Sphere { radius } => (1.0, radius),
        _ => (0.0, 0.0),
    };
    values.extend([
        sphere,
        radius,
        collider3d.layers.len() as f32,
        f32::from(collider3d.mask.is_some()),
    ]);
    values.extend(collider2d.offset.to_array());
    values.extend([
        collider2d.friction,
        collider2d.restitution,
        collider2d.density,
    ]);
    values.extend([
        f32::from(collider2d.sensor),
        f32::from(collider2d.contact_events),
    ]);
    let (polygon, point_x) = match &collider2d.shape {
        ColliderShape2D::Polygon { points } => (1.0, points[1].x),
        _ => (0.0, 0.0),
    };
    values.extend([
        polygon,
        point_x,
        collider2d.layers.len() as f32,
        f32::from(collider2d.mask.is_some()),
    ]);
    for character in [character2d, character3d] {
        let data = world.get_component::<CharacterBody>(character).unwrap();
        values.extend([
            data.floor_max_angle,
            data.floor_snap_length,
            data.safe_margin,
            data.max_step_height,
            data.min_step_width,
        ]);
    }
    values
}

#[test]
fn scripts_send_a_change_to_each_field() {
    let (mut app, entity) = start_with("entity_changer", "EntityChanger");
    let world = &mut app.world;
    let reader = MemoryReader::default();
    reader
        .insert(
            "assets/images/sheet.png",
            include_bytes!("fixtures/sprite_regions/sheet.png").to_vec(),
        )
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(ImageLoader);
    server.load::<Image>("assets/images/sheet.png").unwrap();
    server.poll();
    world.insert_resource(server);
    world.insert_component(
        entity,
        Sprite2D {
            shape: Shape2D::Ring,
            ..Default::default()
        },
    );
    world.insert_component(entity, Transform3D::default());
    world.insert_component(
        entity,
        Mesh3D::new(MeshShape3D::Cube, Material3D::default()),
    );
    world.insert_component(entity, PointLight::new(Color::WHITE, 1.0, 1.0));
    world.insert_component(
        entity,
        SpotLight {
            color: Color::WHITE,
            intensity: 1.0,
            range: 6.0,
            inner_angle: 0.25,
            outer_angle: 0.5,
            shadows: true,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 1.8,
        },
    );
    let body = world.spawn();
    world.insert_component(body, Name("Body".to_owned()));
    world.insert_component(body, Transform3D::default());
    world.insert_component(body, Body::default());
    world.insert_component(body, Collider3D::default());
    let character2d = world.spawn();
    world.insert_component(character2d, Name("Character2D".to_owned()));
    world.insert_component(character2d, Transform2D::default());
    world.insert_component(character2d, Collider2D::default());
    world.insert_component(character2d, CharacterBody::default());
    let character3d = world.spawn();
    world.insert_component(character3d, Name("Character3D".to_owned()));
    world.insert_component(character3d, Transform3D::default());
    world.insert_component(character3d, Collider3D::default());
    world.insert_component(character3d, CharacterBody::default());
    app.step_frames(1, 1.0 / 60.0);
    expect_no_error(&app);

    let spawned3d = named_entity(&app, "Spawned3D");
    let spawned2d = named_entity(&app, "Spawned2D");
    assert_eq!(
        app.world
            .get_component::<Body>(spawned3d)
            .unwrap()
            .gravity_scale,
        2.0
    );
    assert_eq!(
        app.world
            .get_component::<Collider3D>(spawned3d)
            .unwrap()
            .shape,
        ColliderShape3D::Sphere { radius: 2.0 }
    );
    assert_eq!(
        app.world
            .get_component::<Collider2D>(spawned2d)
            .unwrap()
            .shape,
        ColliderShape2D::Circle { radius: 2.0 }
    );
    assert_eq!(
        app.world
            .get_component::<CharacterBody>(spawned2d)
            .unwrap()
            .floor_snap_length,
        0.25
    );

    // Only one field changes in each frame. Thus, a change to a different field cannot send it.
    let mut before = fields(&app, entity);
    for field in 0..before.len() {
        app.step_frames(1, 1.0 / 60.0);
        let after = fields(&app, entity);
        assert!(
            (after[field] - before[field]).abs() > 0.01,
            "Rust did not receive the change to field {field}"
        );
        before = after;
    }
    expect_no_error(&app);
}

#[test]
fn scripts_send_changes_again_after_rust_rejects_them() {
    let (mut app, _) = start_with("invalid_value", "InvalidValue");
    let moved = app.world.spawn();
    app.world.insert_component(moved, Transform2D::default());
    app.world.insert_component(moved, script("MoveOnce"));
    app.step_frames(3, 1.0 / 60.0);
    expect_error(&app);

    app.step_frames(3, 1.0 / 60.0);
    assert_eq!(position(&app, moved).x, 5.0);

    set_x(&mut app, moved, 10.0);
    app.step_frames(3, 1.0 / 60.0);
    assert_eq!(position(&app, moved).x, 10.0);
}

/// Adds an entity that its script component rejects, and then an item.
fn start_with_rejected_entity() -> (App, Entity, Entity) {
    let (mut app, counter) = start_with("rejected_entity", "ItemCounter");
    let rejected = app.world.spawn();
    app.world.insert_component(rejected, script("StrictSpeed"));
    set_speed(&mut app, rejected, -1);
    add_item(&mut app);

    app.step_frames(2, 1.0 / 60.0);
    expect_error(&app);
    assert_eq!(position(&app, counter).x, 0.0);
    (app, counter, rejected)
}

fn set_speed(app: &mut App, entity: Entity, speed: i32) {
    set_property(app, entity, "speed", speed);
}

fn set_property(app: &mut App, entity: Entity, name: &str, value: i32) {
    let scripts = app
        .world
        .get_component_mut::<ScriptComponents>(entity)
        .unwrap();
    scripts.0[0].props.insert(name.to_string(), value.into());
}

#[test]
fn scripts_continue_after_another_tool_removes_a_rejected_entity() {
    let (mut app, counter, rejected) = start_with_rejected_entity();
    app.world.despawn(rejected);
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(position(&app, counter).x, 1.0);
}

#[test]
fn scripts_continue_after_another_tool_corrects_a_rejected_entity() {
    let (mut app, counter, rejected) = start_with_rejected_entity();
    set_speed(&mut app, rejected, 1);
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(position(&app, counter).x, 1.0);
}

#[test]
fn scripts_lose_an_entity_that_another_tool_removes_while_the_steps_fail() {
    let (mut app, counter) = start_with("rejected_entity", "ItemCounter");
    let item = add_item(&mut app);
    run(&mut app);
    assert_eq!(position(&app, counter).x, 1.0);

    let rejected = app.world.spawn();
    app.world.insert_component(rejected, script("StrictSpeed"));
    set_speed(&mut app, rejected, -1);
    app.world.despawn(item);
    app.step_frames(2, 1.0 / 60.0);
    expect_error(&app);

    set_speed(&mut app, rejected, 1);
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(position(&app, counter).x, 0.0);
}

#[test]
fn a_script_error_does_not_send_accepted_changes_again() {
    let (mut app, entity) = start_with("script_error", "MoveInFixedUpdate");
    let thrower = app.world.spawn();
    app.world.insert_component(thrower, script("ThrowInUpdate"));
    app.step_frames(5, 1.0 / 60.0);
    assert_eq!(position(&app, entity).x, 5.0);
    expect_error(&app);

    set_x(&mut app, entity, 10.0);
    app.step_frames(4, 1.0 / 60.0);
    assert_eq!(position(&app, entity).x, 10.0);
}

#[test]
fn scripts_keep_a_change_after_an_error_during_the_comparison() {
    let (mut app, entity) = start_with("comparison_error", "InvalidColor");
    app.world.insert_component(entity, Sprite2D::default());
    app.step_frames(2, 1.0 / 60.0);
    expect_error(&app);

    app.step_frames(3, 1.0 / 60.0);
    assert_eq!(position(&app, entity).x, 5.0);
}

#[test]
fn scripts_send_a_change_that_a_property_makes_during_the_add() {
    let (mut app, entity) = start_with("start_position", "StartPosition");
    set_property(&mut app, entity, "startX", 5);
    run(&mut app);
    assert_eq!(position(&app, entity).x, 5.0);
}

#[test]
fn scripts_add_an_entity_once_when_they_reject_the_next_entity() {
    let (mut app, counter) = start_with("add_counter", "AddCounter");
    let rejected = app.world.spawn();
    app.world.insert_component(rejected, script("StrictSpeed"));
    set_speed(&mut app, rejected, -1);
    app.step_frames(3, 1.0 / 60.0);
    expect_error(&app);

    set_speed(&mut app, rejected, 1);
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(position(&app, counter), Vec2::ONE);
}

#[test]
fn scripts_start_an_entity_once_when_a_different_script_causes_an_error() {
    let (mut app, counter) = start_with("add_counter", "AddCounter");
    let thrower = app.world.spawn();
    app.world.insert_component(thrower, script("ThrowOnce"));
    app.step_frames(3, 1.0 / 60.0);
    expect_error(&app);
    assert_eq!(position(&app, counter), Vec2::ONE);
}

#[test]
fn rust_sends_the_full_data_of_an_accepted_entity_only_once() {
    let (mut app, counter) = start_with("data_counter", "DataCounter");
    run(&mut app);
    assert_eq!(position(&app, counter).x, 1.0);

    add_item(&mut app);
    run(&mut app);
    assert_eq!(position(&app, counter).x, 2.0);
}

#[test]
fn scripts_do_not_send_an_unchanged_entity_after_they_add_it() {
    let (mut app, _) = start_with("add_counter", "AddCounter");
    let item = add_item(&mut app);
    let rejected = app.world.spawn();
    app.world.insert_component(rejected, script("StrictSpeed"));
    set_speed(&mut app, rejected, -1);
    app.step_frames(2, 1.0 / 60.0);
    expect_error(&app);

    // The scripts already added the item, so they have its old position.
    set_x(&mut app, item, 3.0);
    set_speed(&mut app, rejected, 1);
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(position(&app, item).x, 3.0);
}

#[test]
fn a_reload_sends_the_current_data_of_all_entities_again() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reload");
    let entry_file = folder.join("index.ts");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        &entry_file,
        format!("import {:?};\n", fixture_file("item_counter")),
    )
    .unwrap();
    let (mut app, counter) = start_with_file(&entry_file, "ItemCounter");
    add_item(&mut app);
    run(&mut app);
    assert_eq!(position(&app, counter).x, 1.0);

    set_x(&mut app, counter, 9.0);
    let later = SystemTime::now() + Duration::from_secs(10);
    File::options()
        .write(true)
        .open(&entry_file)
        .unwrap()
        .set_modified(later)
        .unwrap();
    run(&mut app);

    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.reload_count, 2);
    assert_eq!(position(&app, counter).x, 1.0);
}

#[test]
fn a_script_error_gives_the_message_that_the_script_threw() {
    let (mut app, _) = start_with("script_error", "MoveInFixedUpdate");
    let thrower = app.world.spawn();
    app.world.insert_component(thrower, script("ThrowInUpdate"));
    app.step_frames(5, 1.0 / 60.0);
    let error = last_error(&app).expect("the script step did not fail");
    assert!(
        error.contains("This error is part of the test"),
        "the error does not give the message: {error}"
    );
}

#[test]
fn a_script_can_set_the_scene_tonemap() {
    use phi_scene::{PostProcessSettings, Tonemap};

    let (mut app, _) = start_with("tonemap", "TonePicker");
    run(&mut app);
    assert_eq!(
        app.world
            .get_resource::<PostProcessSettings>()
            .unwrap()
            .tonemap,
        Tonemap::TonyMcMapface
    );
}

#[test]
fn post_process_set_refuses_an_unknown_tonemap_at_the_call() {
    use phi_scene::{PostProcessSettings, Tonemap};

    let (mut app, _) = start_with("tonemap", "InvalidTonePicker");
    run(&mut app);
    let settings = app.world.get_resource::<PostProcessSettings>().unwrap();
    assert_eq!(settings.tonemap, Tonemap::PbrNeutral);
}

#[test]
fn scripts_create_and_change_spot_lights() {
    use phi_core::Name;

    let (mut app, entity) = start_with("spot_light", "SpotChanger");
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        SpotLight {
            color: Color::WHITE,
            intensity: 1.0,
            range: 6.0,
            inner_angle: 0.25,
            outer_angle: 0.5,
            shadows: true,
            shadow_depth_bias: 0.25,
            shadow_normal_bias: 0.5,
        },
    );

    run(&mut app);
    assert_eq!(
        app.world
            .get_component::<SpotLight>(entity)
            .unwrap()
            .intensity,
        4.0
    );
    let updated = app.world.get_component::<SpotLight>(entity).unwrap();
    assert_eq!(updated.shadow_depth_bias, 0.125);
    assert_eq!(updated.shadow_normal_bias, 0.75);
    let spawned = app
        .world
        .query::<SpotLight>()
        .into_iter()
        .find(|(id, _)| {
            app.world
                .get_component::<Name>(*id)
                .is_some_and(|name| name.0 == "New lamp")
        })
        .expect("the script created a spot light");
    assert_eq!(spawned.1.range, 8.0);
    assert!(!spawned.1.shadows);
    assert_eq!(spawned.1.shadow_depth_bias, 0.5);
    assert_eq!(spawned.1.shadow_normal_bias, 0.25);
}

#[test]
fn scripts_refuse_invalid_spot_cone_angles() {
    let (mut app, entity) = start_with("spot_invalid", "InvalidSpot");
    app.world.insert_component(
        entity,
        SpotLight {
            color: Color::WHITE,
            intensity: 1.0,
            range: 3.0,
            inner_angle: 0.25,
            outer_angle: 0.5,
            shadows: false,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 1.8,
        },
    );
    run(&mut app);
    let light = app.world.get_component::<SpotLight>(entity).unwrap();
    assert_eq!((light.inner_angle, light.outer_angle), (0.25, 0.5));
    assert_eq!(app.world.query::<SpotLight>().len(), 1);
}

fn check_script_spot_angles(inner: f32, outer: f32, expected: f64) {
    let (mut app, entity) = start_with("spot_boundary", "SpotBoundary");
    app.world
        .get_component_mut::<ScriptComponents>(entity)
        .unwrap()
        .0[0]
        .props
        .insert("expectedAngle".to_owned(), serde_json::json!(expected));
    app.world.insert_component(
        entity,
        SpotLight {
            color: Color::WHITE,
            intensity: 1.0,
            range: 3.0,
            inner_angle: inner,
            outer_angle: outer,
            shadows: false,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 1.8,
        },
    );
    run(&mut app);
    let light = app.world.get_component::<SpotLight>(entity).unwrap();
    assert_eq!(light.intensity, 2.0);
    assert_eq!(
        (light.inner_angle, light.outer_angle),
        (expected as f32, expected as f32)
    );
}

#[test]
fn scripts_receive_the_maximum_spot_angle_from_rust() {
    check_script_spot_angles(
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::FRAC_PI_2,
        std::f64::consts::FRAC_PI_2,
    );
}

#[test]
fn scripts_receive_normalized_native_spot_angles() {
    check_script_spot_angles(f32::NAN, f32::INFINITY, 0.0);
}

#[test]
fn a_script_disables_the_vignette() {
    let (mut app, _) = start_with("vignette", "VignettePicker");
    run(&mut app);
    let post_process = app
        .world
        .get_resource::<phi_scene::PostProcessSettings>()
        .unwrap();
    assert_eq!(post_process.vignette, 0.0);
}

#[test]
fn post_process_set_refuses_a_wrong_vignette_at_the_call() {
    let (mut app, _) = start_with("vignette", "InvalidVignettePicker");
    run(&mut app);
    let settings = app
        .world
        .get_resource::<phi_scene::PostProcessSettings>()
        .unwrap();
    assert_eq!(settings.vignette, 0.6);
}

#[test]
fn scripts_read_the_tree_and_forget_a_branch_removed_by_rust() {
    use phi_core::Name;
    use phi_scene::despawn_tree;

    let (mut app, reader) = start_with("entity_tree", "TreeReader");
    app.world
        .insert_component(reader, Name("reader".to_owned()));
    let [second, leaf, first] = [app.world.spawn(), app.world.spawn(), app.world.spawn()];
    for (entity, name) in [(second, "second"), (leaf, "leaf"), (first, "first")] {
        app.world.insert_component(entity, Name(name.to_owned()));
    }
    app.world.insert_component(first, script("RemoveLeaf"));
    app.world.insert_component(leaf, script("CountLeafRemoval"));
    set_parent(&mut app.world, first, Some(reader), KeepTransform::Local).unwrap();
    set_parent(&mut app.world, leaf, Some(first), KeepTransform::Local).unwrap();
    set_parent(&mut app.world, second, Some(reader), KeepTransform::Local).unwrap();

    run(&mut app);
    assert_eq!(position(&app, reader).x, 1.0);

    assert!(despawn_tree(&mut app.world, first));
    run(&mut app);
    assert_eq!(position(&app, reader).y, 1.0);
    let transform = app.world.get_component::<Transform2D>(reader).unwrap();
    assert_eq!(transform.rotation, 1.0, "the leaf gets one onDestroy");
}

#[test]
fn scripts_read_the_new_sibling_order_after_a_failed_step() {
    use phi_core::Name;

    let (mut app, root) = start_with("entity_tree", "RetryOrderReader");
    let first = app.world.spawn();
    let second = app.world.spawn();
    for (child, name) in [(first, "first"), (second, "second")] {
        app.world.insert_component(child, Name(name.to_owned()));
        set_parent(&mut app.world, child, Some(root), KeepTransform::Local).unwrap();
    }

    app.tick(0.0);
    assert!(
        last_error(&app).is_some_and(|error| error.contains("The first step fails")),
        "the first update must fail after it links the tree"
    );

    set_parent(&mut app.world, first, Some(root), KeepTransform::Local).unwrap();
    app.tick(0.0);

    assert_eq!(position(&app, root).x, 1.0);
}
