//! The Lampwarden project of the tests. The HUD frame time check in `benches/` also uses it,
//! so it does not depend on the other test modules.

use std::path::{Path, PathBuf};

use phi_core::{App, Entity, Name, Transform3D, Vec3, World};
use phi_engine::{LoadedProject, RunOptions};
use phi_input::GamepadBackend;
use phi_scene::ScriptComponents;
use serde_json::Value;

/// The scene of the courtyard, where the player plays the nights.
pub const GAME_SCENE: &str = "scenes/main.scn";

pub fn project_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden")
}

/// An app of the project that starts in this scene, or in the entry scene of `phi.toml`. It
/// reads no gamepad of the computer, so the gamepad state is the state that a test gives.
pub fn app_in(scene: Option<&str>, options: &RunOptions) -> App {
    let mut project = LoadedProject::load(project_dir()).expect("the project loads");
    if let Some(scene) = scene {
        project.manifest.project.entry_scene = scene.to_owned();
    }
    let mut app = project
        .build_headless_app(options)
        .expect("the scene loads");
    app.world.remove_resource::<GamepadBackend>();
    app
}

/// Changes a script property in the loaded scene before the scripts start.
pub fn set_property(app: &mut App, component: &str, property: &str, value: Value) {
    let entities: Vec<Entity> = app
        .world
        .query::<ScriptComponents>()
        .into_iter()
        .filter(|(_, scripts)| scripts.0.iter().any(|s| s.component == component))
        .map(|(entity, _)| entity)
        .collect();
    for entity in entities {
        let scripts = app
            .world
            .get_component_mut::<ScriptComponents>(entity)
            .unwrap();
        for script in scripts.0.iter_mut().filter(|s| s.component == component) {
            script.props.insert(property.to_string(), value.clone());
        }
    }
}

pub fn entity(world: &World, name: &str) -> Entity {
    world
        .query::<Name>()
        .into_iter()
        .find_map(|(entity, found)| (found.0 == name).then_some(entity))
        .unwrap_or_else(|| panic!("the scene has no entity named {name}"))
}

pub fn position(world: &World, name: &str) -> Vec3 {
    world
        .get_component::<Transform3D>(entity(world, name))
        .unwrap()
        .position
}
