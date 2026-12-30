//! The `[plugins]` table of `phi.toml` turns on the plugins that most games do not need.

use std::collections::BTreeMap;
use std::path::Path;

use phi_engine::{LoadedProject, ProjectError};
use phi_script::ScriptSource;

fn load(settings: &str) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        &format!("[project]\nname = 'Plugins'\n{settings}"),
        BTreeMap::from([("scenes/main.scn".to_owned(), "{}".to_owned())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
}

fn plugins(settings: &str) -> Vec<&'static str> {
    let app = load(settings).unwrap().build_app(true).unwrap();
    app.registered_plugins().to_vec()
}

#[test]
fn a_project_with_the_ragdoll_switch_has_the_ragdoll_plugin_after_the_animation() {
    let plugins = plugins("[plugins]\nragdoll = true\n");
    let position = |name: &str| plugins.iter().position(|plugin| *plugin == name);
    let ragdoll = position("phi_ragdoll").expect("the app has the ragdoll plugin");
    let animation = position("phi_animation").expect("the app has the animation plugin");
    assert!(animation < ragdoll, "{plugins:?}");
}

#[test]
fn a_project_without_the_switch_has_no_ragdoll_plugin() {
    for settings in ["", "[plugins]\n", "[plugins]\nragdoll = false\n"] {
        let plugins = plugins(settings);
        assert!(
            !plugins.contains(&"phi_ragdoll"),
            "{settings:?}: {plugins:?}"
        );
    }
}

#[test]
fn a_project_with_the_cloth_switch_has_the_cloth_plugin_after_the_ragdolls_and_before_the_particles(
) {
    for settings in [
        "[plugins]\ncloth = true\n",
        "[plugins]\nragdoll = true\ncloth = true\n",
    ] {
        let plugins = plugins(settings);
        let position = |name: &str| plugins.iter().position(|plugin| *plugin == name);
        let cloth = position("phi_cloth").expect("the app has the cloth plugin");
        let before = position("phi_ragdoll")
            .or(position("phi_animation"))
            .unwrap();
        let particles = position("phi_particles").unwrap();
        assert!(
            before < cloth && cloth < particles,
            "{settings:?}: {plugins:?}"
        );
    }
}

#[test]
fn a_project_without_the_cloth_switch_has_no_cloth_plugin() {
    for settings in [
        "",
        "[plugins]\n",
        "[plugins]\ncloth = false\n",
        "[plugins]\nragdoll = true\n",
    ] {
        let plugins = plugins(settings);
        assert!(!plugins.contains(&"phi_cloth"), "{settings:?}: {plugins:?}");
    }
}

#[test]
fn an_unknown_plugin_name_gives_the_file_and_the_line() {
    let error = load("[plugins]\nragdol = true\n").unwrap_err().to_string();
    assert_eq!(
        error,
        "phi.toml line 4: plugins: unknown name \"ragdol\". It has ragdoll, cloth. Did you mean \
         ragdoll?"
    );
    let error = load("[plugins]\nclth = true\n").unwrap_err().to_string();
    assert_eq!(
        error,
        "phi.toml line 4: plugins: unknown name \"clth\". It has ragdoll, cloth. Did you mean \
         cloth?"
    );
}

#[test]
fn only_the_ragdoll_plugin_tells_the_scene_checks_that_ragdolls_are_on() {
    for (settings, enabled) in [("[plugins]\nragdoll = true\n", true), ("", false)] {
        let app = load(settings).unwrap().build_app(true).unwrap();
        assert_eq!(
            app.world
                .get_resource::<phi_scene::RagdollsEnabled>()
                .is_some(),
            enabled,
            "{settings:?}"
        );
    }
}

#[test]
fn only_the_cloth_plugin_tells_the_scene_checks_that_cloth_is_on() {
    for (settings, enabled) in [
        ("[plugins]\ncloth = true\n", true),
        ("[plugins]\nragdoll = true\n", false),
        ("", false),
    ] {
        let app = load(settings).unwrap().build_app(true).unwrap();
        assert_eq!(
            app.world
                .get_resource::<phi_scene::ClothEnabled>()
                .is_some(),
            enabled,
            "{settings:?}"
        );
    }
}
