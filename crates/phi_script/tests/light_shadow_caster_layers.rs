//! Tests how scripts read and change the shadow caster layers of lights.

use std::path::Path;

use phi_core::{App, Color, Entity, Name, Transform3D};
use phi_scene::{
    LayerMask, PointLight, ScenePlugin, ScriptAttachment, ScriptComponents, SpotLight,
    ViewLayerNames, ViewLayerSelection,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn names() -> ViewLayerNames {
    ViewLayerNames::new(vec!["lamp_fittings".to_owned()]).unwrap()
}

fn mask(list: &[&str]) -> LayerMask {
    names()
        .mask(&ViewLayerSelection::Names(
            list.iter().map(|name| (*name).to_owned()).collect(),
        ))
        .unwrap()
}

fn start(component: &str) -> (App, Entity, Entity) {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/light_shadow_caster_layers/index.ts"),
        )));
    app.insert_resource(names());
    let lights = [true, false].map(|point| {
        let entity = app.world.spawn();
        app.world.insert_component(entity, Transform3D::default());
        app.world.insert_component(
            entity,
            ScriptComponents(vec![ScriptAttachment {
                component: component.to_owned(),
                props: serde_json::Map::new(),
            }]),
        );
        if point {
            app.world.insert_component(entity, point_light());
        } else {
            app.world.insert_component(entity, spot_light());
        }
        entity
    });
    (app, lights[0], lights[1])
}

fn point_light() -> PointLight {
    PointLight {
        shadow_caster_layers: mask(&["lamp_fittings"]),
        ..PointLight::new(Color::WHITE, 1.0, 8.0)
    }
}

fn spot_light() -> SpotLight {
    SpotLight {
        color: Color::WHITE,
        intensity: 1.0,
        range: 6.0,
        inner_angle: 0.25,
        outer_angle: 0.5,
        shadows: true,
        shadow_depth_bias: 0.02,
        shadow_normal_bias: 1.8,
        shadow_caster_layers: mask(&["lamp_fittings"]),
    }
}

fn run(app: &mut App) {
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
}

fn point(app: &App, entity: Entity) -> &PointLight {
    app.world.get_component::<PointLight>(entity).unwrap()
}

fn spot(app: &App, entity: Entity) -> &SpotLight {
    app.world.get_component::<SpotLight>(entity).unwrap()
}

fn named(app: &App, name: &str) -> Entity {
    app.world
        .entities()
        .into_iter()
        .find(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|value| value.0 == name)
        })
        .unwrap()
}

#[test]
fn a_script_that_changes_only_the_intensity_keeps_the_shadow_caster_layers() {
    let (mut app, lamp, torch) = start("Brighten");
    run(&mut app);
    assert!(point(&app, lamp).intensity > 1.0);
    assert!(spot(&app, torch).intensity > 1.0);
    assert_eq!(
        point(&app, lamp).shadow_caster_layers,
        mask(&["lamp_fittings"])
    );
    assert_eq!(
        spot(&app, torch).shadow_caster_layers,
        mask(&["lamp_fittings"])
    );

    // A tool changes the layers while the game runs.
    app.world
        .get_component_mut::<PointLight>(lamp)
        .unwrap()
        .shadow_caster_layers = mask(&["default"]);
    app.world
        .get_component_mut::<SpotLight>(torch)
        .unwrap()
        .shadow_caster_layers = LayerMask::ALL;
    let (lamp_before, torch_before) = (point(&app, lamp).intensity, spot(&app, torch).intensity);
    run(&mut app);
    assert!(point(&app, lamp).intensity > lamp_before);
    assert!(spot(&app, torch).intensity > torch_before);
    assert_eq!(point(&app, lamp).shadow_caster_layers, mask(&["default"]));
    assert_eq!(spot(&app, torch).shadow_caster_layers, LayerMask::ALL);
}

#[test]
fn a_script_reads_and_changes_the_shadow_caster_layers_and_spawns_a_light_with_them() {
    let (mut app, lamp, torch) = start("Relayer");
    run(&mut app);
    assert_eq!(point(&app, lamp).shadow_caster_layers, mask(&["default"]));
    assert_eq!(spot(&app, torch).shadow_caster_layers, mask(&[]));
    assert_eq!(
        point(&app, named(&app, "Spawned lamp")).shadow_caster_layers,
        mask(&["lamp_fittings"])
    );
    assert_eq!(
        spot(&app, named(&app, "Spawned torch")).shadow_caster_layers,
        mask(&["lamp_fittings"])
    );
}

#[test]
fn an_unknown_layer_name_from_a_script_is_an_error_and_keeps_the_light() {
    let (mut app, lamp, torch) = start("WrongLayers");
    run(&mut app);
    assert_eq!(*point(&app, lamp), point_light());
    assert_eq!(*spot(&app, torch), spot_light());
}
