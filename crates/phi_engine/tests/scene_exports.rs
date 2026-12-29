//! Exports each scene of the examples and the templates after two seconds of play, and loads the
//! export again. The scripts move and reparent entities, so the export is not the file.

use std::path::Path;

use phi_engine::{LoadedProject, RunOptions};
use phi_input::GamepadBackend;
use phi_scene::{export_scene, load_scene_into_world, SceneDocument};

const SCENES: [(&str, &str); 12] = [
    ("examples/animation_gallery", "scenes/gallery-3d.scn"),
    ("examples/animation_gallery", "scenes/gallery-side.scn"),
    ("examples/crystal_runner_3d", "scenes/main.scn"),
    ("examples/lampwarden", "scenes/title.scn"),
    ("examples/lampwarden", "scenes/main.scn"),
    ("examples/material_gallery", "scenes/gallery-2d.scn"),
    ("examples/material_gallery", "scenes/gallery-3d.scn"),
    ("examples/neon_survivors", "scenes/main.scn"),
    ("examples/particle_gallery", "scenes/gallery-2d.scn"),
    ("examples/particle_gallery", "scenes/gallery-3d.scn"),
    ("templates/2d", "scenes/main.scn"),
    ("templates/3d", "scenes/main.scn"),
];

#[test]
fn each_scene_of_the_examples_and_the_templates_exports_a_file_that_loads_again() {
    for (project, scene) in SCENES {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(project);
        let mut project_files = LoadedProject::load(dir).expect("the project loads");
        scene.clone_into(&mut project_files.manifest.project.entry_scene);
        let mut app = project_files
            .build_headless_app(&RunOptions::default())
            .expect("the scene loads");
        // A real gamepad on the test machine must not move its motors.
        app.world.remove_resource::<GamepadBackend>();
        app.startup();
        app.step_frames(120, 1.0 / 60.0);
        let file =
            export_scene(&app.world).unwrap_or_else(|error| panic!("{project}/{scene}: {error}"));
        let file = serde_json::to_value(file).unwrap();
        let file: SceneDocument = serde_json::from_value(file)
            .unwrap_or_else(|error| panic!("{project}/{scene}: {error}"));
        load_scene_into_world(&mut app.world, &file)
            .unwrap_or_else(|error| panic!("{project}/{scene}: {error}"));
    }
}
