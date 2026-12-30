use super::*;

#[test]
fn scripts_add_and_remove_shadow_markers() {
    let (mut app, entity) = start_with("shadow_markers", "ShadowMarkerExample");
    app.step_frames(1, 1.0 / 60.0);
    expect_no_error(&app);
    assert!(app
        .world
        .get_component::<NotShadowReceiver>(entity)
        .is_some());
    let casters = app.world.query::<NotShadowCaster>();
    assert_eq!(casters.len(), 1);
    assert_ne!(casters[0].0, entity);

    app.step_frames(1, 1.0 / 60.0);
    expect_no_error(&app);
    assert!(app
        .world
        .get_component::<NotShadowReceiver>(entity)
        .is_none());
    assert_eq!(app.world.query::<NotShadowCaster>().len(), 1);
}

#[test]
fn scripts_read_and_change_point_light_shadow_settings() {
    let (mut app, entity) = start_with("point_light_shadows", "PointShadowExample");
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        PointLight {
            shadows: true,
            ..PointLight::new(Color::WHITE, 12.0, 8.0)
        },
    );
    app.step_frames(1, 1.0 / 60.0);
    expect_no_error(&app);
    let lights = app.world.query::<PointLight>();
    assert_eq!(lights.len(), 2);
    let current = app.world.get_component::<PointLight>(entity).unwrap();
    assert_eq!(current.shadow_depth_bias, 0.25);
    assert_eq!(current.shadow_normal_bias, 0.5);
    let spawned = lights.iter().find(|(id, _)| *id != entity).unwrap().1;
    assert!(spawned.shadows);
    assert_eq!(spawned.shadow_depth_bias, 0.08);
    app.step_frames(1, 1.0 / 60.0);
    assert!(
        !app.world
            .get_component::<PointLight>(entity)
            .unwrap()
            .shadows
    );
    expect_no_error(&app);
}

#[test]
fn a_script_can_set_the_scene_tonemap() {
    use phi_scene::{PostProcessSettings, Tonemap};

    let (mut app, _) = start_with("tonemap", "TonePicker");
    run(&mut app);
    assert_eq!(
        app.world
            .get_resource::<PostProcessSettings>()
            .unwrap()
            .tonemap,
        Tonemap::TonyMcMapface
    );
}

#[test]
fn post_process_set_refuses_an_unknown_tonemap_at_the_call() {
    use phi_scene::{PostProcessSettings, Tonemap};

    let (mut app, _) = start_with("tonemap", "InvalidTonePicker");
    run(&mut app);
    let settings = app.world.get_resource::<PostProcessSettings>().unwrap();
    assert_eq!(settings.tonemap, Tonemap::PbrNeutral);
}

#[test]
fn scripts_create_and_change_spot_lights() {
    use phi_core::Name;

    let (mut app, entity) = start_with("spot_light", "SpotChanger");
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        SpotLight {
            color: Color::WHITE,
            intensity: 1.0,
            range: 6.0,
            inner_angle: 0.25,
            outer_angle: 0.5,
            shadows: true,
            shadow_depth_bias: 0.25,
            shadow_normal_bias: 0.5,
            shadow_caster_layers: phi_scene::LayerMask::ALL,
        },
    );

    run(&mut app);
    assert_eq!(
        app.world
            .get_component::<SpotLight>(entity)
            .unwrap()
            .intensity,
        4.0
    );
    let updated = app.world.get_component::<SpotLight>(entity).unwrap();
    assert_eq!(updated.shadow_depth_bias, 0.125);
    assert_eq!(updated.shadow_normal_bias, 0.75);
    let spawned = app
        .world
        .query::<SpotLight>()
        .into_iter()
        .find(|(id, _)| {
            app.world
                .get_component::<Name>(*id)
                .is_some_and(|name| name.0 == "New lamp")
        })
        .expect("the script created a spot light");
    assert_eq!(spawned.1.range, 8.0);
    assert!(!spawned.1.shadows);
    assert_eq!(spawned.1.shadow_depth_bias, 0.5);
    assert_eq!(spawned.1.shadow_normal_bias, 0.25);
}

#[test]
fn scripts_refuse_invalid_spot_cone_angles() {
    let (mut app, entity) = start_with("spot_invalid", "InvalidSpot");
    app.world.insert_component(
        entity,
        SpotLight {
            color: Color::WHITE,
            intensity: 1.0,
            range: 3.0,
            inner_angle: 0.25,
            outer_angle: 0.5,
            shadows: false,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 1.8,
            shadow_caster_layers: phi_scene::LayerMask::ALL,
        },
    );
    run(&mut app);
    let light = app.world.get_component::<SpotLight>(entity).unwrap();
    assert_eq!((light.inner_angle, light.outer_angle), (0.25, 0.5));
    assert_eq!(app.world.query::<SpotLight>().len(), 1);
}

fn check_script_spot_angles(inner: f32, outer: f32, expected: f64) {
    let (mut app, entity) = start_with("spot_boundary", "SpotBoundary");
    app.world
        .get_component_mut::<ScriptComponents>(entity)
        .unwrap()
        .0[0]
        .props
        .insert("expectedAngle".to_owned(), serde_json::json!(expected));
    app.world.insert_component(
        entity,
        SpotLight {
            color: Color::WHITE,
            intensity: 1.0,
            range: 3.0,
            inner_angle: inner,
            outer_angle: outer,
            shadows: false,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 1.8,
            shadow_caster_layers: phi_scene::LayerMask::ALL,
        },
    );
    run(&mut app);
    let light = app.world.get_component::<SpotLight>(entity).unwrap();
    assert_eq!(light.intensity, 2.0);
    assert_eq!(
        (light.inner_angle, light.outer_angle),
        (expected as f32, expected as f32)
    );
}

#[test]
fn scripts_receive_the_maximum_spot_angle_from_rust() {
    check_script_spot_angles(
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::FRAC_PI_2,
        std::f64::consts::FRAC_PI_2,
    );
}

#[test]
fn scripts_receive_normalized_native_spot_angles() {
    check_script_spot_angles(f32::NAN, f32::INFINITY, 0.0);
}

#[test]
fn a_script_disables_the_vignette() {
    let (mut app, _) = start_with("vignette", "VignettePicker");
    run(&mut app);
    let post_process = app
        .world
        .get_resource::<phi_scene::PostProcessSettings>()
        .unwrap();
    assert_eq!(post_process.vignette, 0.0);
}

#[test]
fn post_process_set_refuses_a_wrong_vignette_at_the_call() {
    let (mut app, _) = start_with("vignette", "InvalidVignettePicker");
    run(&mut app);
    let settings = app
        .world
        .get_resource::<phi_scene::PostProcessSettings>()
        .unwrap();
    assert_eq!(settings.vignette, 0.6);
}
