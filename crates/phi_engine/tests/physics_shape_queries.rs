use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, Transform3D, Vec3};
use phi_engine::LoadedProject;
use phi_scene::{Collider3D, ColliderShape3D};
use phi_script::{ScriptRuntime, ScriptSource};

fn app(probe: &str) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_shape_queries/scripts/index.ts");
    LoadedProject::from_sources(
        include_str!("fixtures/physics_shape_queries/phi.toml"),
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            include_str!("fixtures/physics_shape_queries/scenes/main.scn")
                .replace("ShapeProbe", probe),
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
    let mut app = app("ShapeProbe");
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

#[test]
fn a_shape_cast_gives_the_distance_to_a_floor_that_is_much_larger_than_the_shape() {
    let mut app = app("WideFloorProbe");
    let floor = app.world.spawn();
    app.world
        .insert_component(floor, Name("Wide floor".to_owned()));
    app.world
        .insert_component(floor, Transform3D::from_xyz(0.0, -100.0, 0.0));
    app.world.insert_component(
        floor,
        Collider3D {
            shape: ColliderShape3D::Box {
                half_extents: Vec3::new(200.0, 0.5, 200.0),
            },
            ..Default::default()
        },
    );
    app.step_frames(1, 1.0 / 60.0);
    let scripts = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(scripts.first_error(), None);
    assert_eq!(position(&app, "Results").x, 1.0);
}
