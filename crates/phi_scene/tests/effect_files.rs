//! Tests that `.vfx` effect files load through `ScenePlugin` and that a bad field gives the
//! file, the JSON path and the message of the Particles HLDD.

use std::sync::Arc;
use std::time::Duration;

use phi_asset::{AssetError, AssetKind, AssetPath, AssetServer, MemoryReader, WaitError};
use phi_core::App;
use phi_scene::{EmitterDesc, ParticleEffect, ScenePlugin};
use serde_json::{json, Value};

#[path = "effect_files/emitter_fields.rs"]
mod emitter_fields;
#[path = "effect_files/field_checks.rs"]
mod field_checks;
#[path = "effect_files/image_links.rs"]
mod image_links;

const SPARKS: &str = "assets/effects/rift-sparks.vfx";

fn load_effect(path: &str, file: &Value) -> Result<Arc<ParticleEffect>, AssetError> {
    load_effect_text(path, &file.to_string())
}

fn load_effect_text(path: &str, text: &str) -> Result<Arc<ParticleEffect>, AssetError> {
    let reader = MemoryReader::default();
    reader.insert(path, text.as_bytes().to_vec()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<ParticleEffect>(path).unwrap();
    match server.wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2)) {
        Ok(()) => Ok(server
            .assets::<ParticleEffect>()
            .get(handle)
            .unwrap()
            .clone()),
        Err(WaitError::Failed(error)) => Err(error),
        Err(error) => panic!("{path} did not load: {error}"),
    }
}

/// Loads one emitter named `sparks` with a lifetime of 1 and the given fields.
fn load_emitter(fields: Value) -> EmitterDesc {
    let mut emitter = json!({ "name": "sparks", "lifetime": 1 });
    emitter
        .as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());
    let effect = load_effect(SPARKS, &json!({ "emitters": [emitter] }))
        .unwrap_or_else(|error| panic!("the emitter must load: {error}"));
    effect.emitters()[0].clone()
}

/// Gives the message that the user sees for the parse error of an effect.
fn effect_error(path: &str, file: &Value) -> String {
    effect_text_error(path, &file.to_string())
}

fn effect_text_error(path: &str, text: &str) -> String {
    match load_effect_text(path, text) {
        Ok(_) => panic!("{path} must not load"),
        Err(
            error @ AssetError::Parse {
                kind: AssetKind::Effect,
                ..
            },
        ) => error.to_string(),
        Err(error) => panic!("{path} must give a parse error of an effect: {error:?}"),
    }
}

#[test]
fn effect_file_refuses_a_key_two_times_with_its_json_path() {
    let error = effect_text_error(
        SPARKS,
        "{\"emitters\": [{\"name\": \"sparks\",\n \"lifetime\": 1, \"lifetime\": 2}]}",
    );
    assert!(
        error.starts_with(
            "assets/effects/rift-sparks.vfx: the file is not a valid Effect: emitters[0].lifetime: \
             the object has the key \"lifetime\" two times at line 2"
        ),
        "{error}"
    );
}

#[test]
fn effect_file_reports_unknown_field_with_json_path() {
    let file = json!({ "emitters": [{ "name": "sparks", "lifetime": 1, "spred_degrees": 30 }] });
    assert_eq!(
        effect_error(SPARKS, &file),
        r#"assets/effects/rift-sparks.vfx: the file is not a valid Effect: emitters[0]: unknown field "spred_degrees". Did you mean "spread_degrees"?"#
    );
}
