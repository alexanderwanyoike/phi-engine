//! The particle gallery example runs its effects headless in 2D and in 3D.

use std::collections::BTreeSet;
use std::path::Path;

use phi_engine::asset::AssetServer;
use phi_engine::core::App;
use phi_engine::render::FrameDesc;
use phi_engine::scene::{ParticlePlace, Particles};
use phi_engine::LoadedProject;
use phi_script::ScriptRuntime;

const SCENES: [(&str, bool); 2] = [
    ("scenes/gallery-3d.scn", true),
    ("scenes/gallery-2d.scn", false),
];

const EFFECTS: [&str; 4] = [
    "assets/effects/ring-sparks.vfx",
    "assets/effects/smoke-column.vfx",
    "assets/effects/fire.vfx",
    "assets/effects/trail.vfx",
];

/// Runs the scene for one second.
fn run(scene: &str) -> App {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/particle_gallery");
    let project = LoadedProject::load(folder);
    assert!(
        project.is_ok(),
        "the example does not load: {:?}",
        project.as_ref().err()
    );
    let mut project = project.unwrap();
    project.manifest.project.entry_scene = scene.to_owned();
    let mut app = project.build_app(true).expect("the app builds");
    app.startup();
    app.step_frames(60, 1.0 / 60.0);
    let scripts = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(scripts.first_error(), None, "{scene}");
    app
}

/// The effects of the draws with live particles, and the draws in the wrong dimension.
fn drawn_effects(app: &App, in_3d: bool) -> (BTreeSet<String>, usize) {
    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    let server = app.world.get_resource::<AssetServer>().unwrap();
    let mut wrong_place = 0;
    let effects = frame
        .particles
        .draws
        .draws
        .iter()
        .filter(|draw| !draw.instances.is_empty())
        .inspect(|draw| {
            if matches!(draw.place, ParticlePlace::ThreeD { .. }) != in_3d {
                wrong_place += 1;
            }
        })
        .filter_map(|draw| app.world.get_component::<Particles>(draw.entity))
        .filter_map(|particles| server.path(particles.effect))
        .map(ToString::to_string)
        .collect();
    (effects, wrong_place)
}

#[test]
fn each_gallery_scene_draws_its_four_effects() {
    for (scene, in_3d) in SCENES {
        let app = run(scene);
        let (effects, wrong_place) = drawn_effects(&app, in_3d);
        let expected: BTreeSet<String> = EFFECTS.map(str::to_owned).into();
        assert_eq!(effects, expected, "{scene}");
        assert_eq!(wrong_place, 0, "{scene}: draws in the wrong dimension");
    }
}
