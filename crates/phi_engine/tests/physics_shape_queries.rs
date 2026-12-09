use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, Transform3D, Vec3};
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};

fn app() -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_shape_queries/scripts/index.ts");
    LoadedProject::from_sources(
        include_str!("fixtures/physics_shape_queries/phi.toml"),
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            include_str!("fixtures/physics_shape_queries/scenes/main.scn").to_owned(),
        )]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn position(app: &App, name: &str) -> Vec3 {
    let id = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, n)| n.0 == name)
        .unwrap()
        .0;
    app.world.get_component::<Transform3D>(id).unwrap().position
}

#[test]
fn a_shape_cast_stops_at_a_wall_and_overlaps_use_the_same_filters() {
    let mut app = app();
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    let cast = position(&app, "Cast hit");
    assert!((cast.x - 3.3).abs() < 0.01, "{cast:?}");
    assert!((cast.y - 3.5).abs() < 0.01, "{cast:?}");
    assert!(cast.z < -0.99, "{cast:?}");
    assert_eq!(position(&app, "Overlap hit"), Vec3::new(2.0, 3.0, 1.0));
    let validation = position(&app, "Results");
    assert_eq!(validation.x, 4.0);
    assert!((validation.y - 3.3).abs() < 0.01);
    assert_eq!(validation.z, 0.0);
}
