//! A missing image of an effect file shows in the state of each entity that plays the effect.

use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader, WaitError};
use phi_core::{App, Entity, Name};
use phi_particles::ParticlesPlugin;
use phi_scene::{EmitterPatch, ParticleEffect, Particles, ParticlesState, ScenePlugin};
use serde_json::json;

const IMAGE: &str = "assets/images/spark.png";
const FIRST: &str = "assets/effects/first.vfx";
const SECOND: &str = "assets/effects/second.vfx";
const RED: &[u8] = include_bytes!("../../phi_engine/tests/fixtures/asset_reload/red.png");
const STEP: f32 = 1.0 / 64.0;

/// An app with the entities `First A` and `First B` that play the effect `FIRST`, and `Second`
/// that plays `SECOND`. Both effects use `IMAGE`.
fn app(reader: &MemoryReader) -> App {
    let effect =
        json!({ "emitters": [{ "name": "sparks", "lifetime": 1, "rate": 8, "image": IMAGE }] });
    for path in [FIRST, SECOND] {
        reader
            .insert(path, effect.to_string().into_bytes())
            .unwrap();
    }
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader.clone()))
        .add_plugin(ScenePlugin)
        .add_plugin(ParticlesPlugin);
    for (name, path) in [("First A", FIRST), ("First B", FIRST), ("Second", SECOND)] {
        let effect = server(&mut app).load::<ParticleEffect>(path).unwrap();
        let entity = app.world.spawn();
        app.world.insert_component(entity, Name(name.to_owned()));
        app.world.insert_component(entity, Particles::new(effect));
    }
    let effects = [FIRST, SECOND].map(|path| AssetPath::new(path).unwrap());
    server(&mut app)
        .wait_ready(&effects, Duration::from_secs(2))
        .unwrap();
    app
}

fn server(app: &mut App) -> &mut AssetServer {
    app.world.get_resource_mut::<AssetServer>().unwrap()
}

fn wait_for_image(app: &mut App) -> Result<(), WaitError> {
    let image = [AssetPath::new(IMAGE).unwrap()];
    server(app).wait_ready(&image, Duration::from_secs(2))
}

/// The error of each entity with particles, by name.
fn errors(app: &App) -> Vec<(String, Option<String>)> {
    let mut errors: Vec<_> = app
        .world
        .query::<ParticlesState>()
        .into_iter()
        .map(|(entity, state)| (name(app, entity), state.error.clone()))
        .collect();
    errors.sort();
    errors
}

fn name(app: &App, entity: Entity) -> String {
    app.world.get_component::<Name>(entity).unwrap().0.clone()
}

fn id(app: &App, name: &str) -> u64 {
    let (entity, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .unwrap();
    entity.to_u64()
}

#[test]
fn each_entity_of_each_effect_shows_the_missing_image_until_a_good_save() {
    let reader = MemoryReader::default();
    let mut app = app(&reader);
    assert!(matches!(
        wait_for_image(&mut app),
        Err(WaitError::Failed(_))
    ));
    app.step_frames(2, STEP);

    let missing = |name: &str| {
        Some(format!(
            "{name} (entity {}): {IMAGE}: the file is not in the project",
            id(&app, name)
        ))
    };
    assert_eq!(
        errors(&app),
        vec![
            ("First A".to_owned(), missing("First A")),
            ("First B".to_owned(), missing("First B")),
            ("Second".to_owned(), missing("Second")),
        ]
    );

    reader.insert(IMAGE, RED.to_vec()).unwrap();
    server(&mut app).reload(AssetPath::new(IMAGE).unwrap().file());
    wait_for_image(&mut app).unwrap();
    app.step_frames(1, STEP);

    assert_eq!(
        errors(&app),
        vec![
            ("First A".to_owned(), None),
            ("First B".to_owned(), None),
            ("Second".to_owned(), None),
        ]
    );
}

#[test]
fn the_file_error_comes_before_the_image_error_and_the_image_error_before_a_patch_error() {
    let reader = MemoryReader::default();
    let mut app = app(&reader);
    assert!(matches!(
        wait_for_image(&mut app),
        Err(WaitError::Failed(_))
    ));
    let entity = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Second")
        .unwrap()
        .0;
    let particles = app.world.get_component_mut::<Particles>(entity).unwrap();
    particles
        .emitters
        .insert("smoke".to_owned(), EmitterPatch::default());
    let error = |app: &App| {
        app.world
            .get_component::<ParticlesState>(entity)
            .unwrap()
            .error
            .clone()
            .unwrap()
    };
    let label = format!("Second (entity {})", entity.to_u64());
    app.step_frames(1, STEP);
    assert_eq!(
        error(&app),
        format!("{label}: {IMAGE}: the file is not in the project")
    );

    reader.insert(SECOND, b"{".to_vec()).unwrap();
    server(&mut app).reload(AssetPath::new(SECOND).unwrap().file());
    let second = [AssetPath::new(SECOND).unwrap()];
    assert!(server(&mut app)
        .wait_ready(&second, Duration::from_secs(2))
        .is_err());
    app.step_frames(1, STEP);
    assert!(
        error(&app).starts_with(&format!(
            "{label}: {SECOND}: the file is not a valid Effect"
        )),
        "{}",
        error(&app)
    );

    reader.insert(IMAGE, RED.to_vec()).unwrap();
    let effect =
        json!({ "emitters": [{ "name": "sparks", "lifetime": 1, "rate": 8, "image": IMAGE }] });
    reader
        .insert(SECOND, effect.to_string().into_bytes())
        .unwrap();
    server(&mut app).reload(AssetPath::new(SECOND).unwrap().file());
    server(&mut app).reload(AssetPath::new(IMAGE).unwrap().file());
    server(&mut app)
        .wait_ready(&second, Duration::from_secs(2))
        .unwrap();
    wait_for_image(&mut app).unwrap();
    app.step_frames(1, STEP);
    assert_eq!(
        error(&app),
        format!("{label}: {SECOND} has no emitter \"smoke\". It has sparks.")
    );
}
