use phi_core::{Color, Quat, Transform3D, Vec3, World};
use phi_scene::{
    apply_scene_command, SceneCommand, SetSpotLightArgs, SpawnSpotLightArgs, SpotLightFile,
    ViewLayerSelection,
};
use serde_json::json;

#[test]
fn a_zero_quaternion_does_not_change_an_entity() {
    let mut world = World::new();
    let entity = world.spawn();
    let original = Transform3D::default().with_rotation(Quat::from_rotation_x(0.5));
    world.insert_component(entity, original);
    let command = serde_json::from_value(json!({
        "type": "update_entity",
        "id": entity.to_u64(),
        "x": 4.0,
        "rotation3d": [0, 0, 0, 0]
    }))
    .unwrap();

    let error = apply_scene_command(&mut world, command).unwrap_err();
    assert!(error.to_string().contains("finite and not zero"));
    assert_eq!(world.get_component::<Transform3D>(entity), Some(&original));
}

#[test]
fn an_entity_update_accepts_a_finite_quaternion_and_keeps_the_scalar_yaw() {
    let mut world = World::new();
    let entity = world.spawn();
    world.insert_component(entity, Transform3D::default());
    let update = |world: &mut World, fields: serde_json::Value| {
        let mut command = json!({ "type": "update_entity", "id": entity.to_u64() });
        command
            .as_object_mut()
            .unwrap()
            .extend(fields.as_object().unwrap().clone());
        apply_scene_command(world, serde_json::from_value(command).unwrap()).unwrap();
    };

    update(&mut world, json!({ "rotation": 0.5 }));
    assert_eq!(
        world.get_component::<Transform3D>(entity).unwrap().rotation,
        Quat::from_rotation_y(0.5)
    );
    update(
        &mut world,
        json!({ "rotation3d": [2.0, 0.0, 0.0, 0.0], "x": 3.0 }),
    );
    let transform = world.get_component::<Transform3D>(entity).unwrap();
    assert_eq!(transform.position, Vec3::new(3.0, 0.0, 0.0));
    assert_eq!(transform.rotation, Quat::from_xyzw(1.0, 0.0, 0.0, 0.0));
}

#[test]
fn spot_light_commands_refuse_nonfinite_angles_before_mutating_the_world() {
    let mut world = World::new();
    let light = SpotLightFile {
        shadow_depth_bias: 0.02,
        shadow_normal_bias: 1.8,
        color: Color::WHITE,
        intensity: 1.0,
        range: 5.0,
        inner_angle: 0.25,
        outer_angle: 0.5,
        shadows: false,
        shadow_caster_layers: ViewLayerSelection::All,
    };
    let spawn = SceneCommand::SpawnSpotLight(SpawnSpotLightArgs {
        name: None,
        tag: None,
        position: [0.0; 3],
        rotation: [0.0, f32::NAN, 0.0],
        light: light.clone(),
    });
    assert!(apply_scene_command(&mut world, spawn).is_err());
    assert!(world.entities().is_empty());

    let entity = world.spawn();
    let original = Transform3D::default();
    world.insert_component(entity, original);
    let update = SceneCommand::SetSpotLight(SetSpotLightArgs {
        id: entity.to_u64(),
        position: Some([2.0, 0.0, 0.0]),
        rotation: Some([0.0, f32::INFINITY, 0.0]),
        light,
    });
    assert!(apply_scene_command(&mut world, update).is_err());
    assert_eq!(world.get_component::<Transform3D>(entity), Some(&original));
}
