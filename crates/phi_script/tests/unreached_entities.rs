//! Entities that no script reached cost the script step much less than entities whose engine data
//! a script got. Most entities of a level are geometry that no script touches, so a step that read
//! all their values made a scene of 1,000 entities run at about 37 fps.

use std::path::Path;
use std::time::{Duration, Instant};

use phi_core::{App, Color, Tag, Transform2D, Transform3D};
use phi_input::InputPlugin;
use phi_scene::{
    Material3D, Mesh3D, MeshShape3D, PointLight, ScenePlugin, ScriptAttachment, ScriptComponents,
    SpotLight, Sprite2D,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const ENTITIES: usize = 2_000;
const FRAMES: u32 = 20;
const RUNS: usize = 3;

/// A scene with one scripted mover and many level entities. Only the reacher gets their data.
fn app(reached: bool) -> App {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/unreached_entities/index.ts"),
        )));
    let mover = app.world.spawn();
    app.world.insert_component(mover, Transform3D::default());
    let components = if reached {
        vec!["Mover", "Reacher"]
    } else {
        vec!["Mover"]
    };
    app.world.insert_component(
        mover,
        ScriptComponents(
            components
                .into_iter()
                .map(|component| ScriptAttachment {
                    component: component.to_owned(),
                    props: serde_json::Map::new(),
                })
                .collect(),
        ),
    );
    for _ in 0..ENTITIES {
        let entity = app.world.spawn();
        app.world.insert_component(entity, Tag("level".to_owned()));
        app.world.insert_component(entity, Transform3D::default());
        app.world.insert_component(entity, Transform2D::default());
        app.world.insert_component(entity, Sprite2D::default());
        app.world.insert_component(
            entity,
            Mesh3D::new(MeshShape3D::Cube, Material3D::default()),
        );
        app.world
            .insert_component(entity, PointLight::new(Color::WHITE, 1.0, 1.0));
        app.world.insert_component(
            entity,
            SpotLight {
                color: Color::WHITE,
                intensity: 1.0,
                range: 6.0,
                inner_angle: 0.25,
                outer_angle: 0.5,
                shadows: false,
                shadow_depth_bias: 0.02,
                shadow_normal_bias: 1.8,
                shadow_caster_layers: phi_scene::LayerMask::ALL,
            },
        );
    }
    app
}

/// The best time of the frames after the first, in which the scripts start.
fn best_frames_time(reached: bool) -> Duration {
    (0..RUNS)
        .map(|_| {
            let mut app = app(reached);
            app.step_frames(2, 1.0 / 60.0);
            let start = Instant::now();
            app.step_frames(FRAMES, 1.0 / 60.0);
            let elapsed = start.elapsed();
            let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
            assert_eq!(runtime.last_error(), None);
            elapsed
        })
        .min()
        .unwrap()
}

#[test]
fn engine_data_of_unreached_entities_does_not_slow_the_step() {
    let unreached = best_frames_time(false);
    let reached = best_frames_time(true);
    // Rust sends the same data in both scenes, so only the comparison in the scripts differs.
    // In a debug build the reached scene took about 2.3 times as long. Before, the scripts
    // compared all entities, so both scenes took the same time.
    assert!(
        1.5 * unreached.as_secs_f64() <= reached.as_secs_f64(),
        "{ENTITIES} level entities took {unreached:?} when no script reached them and {reached:?} when a script got their data"
    );
}
