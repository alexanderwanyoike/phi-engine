use phi_core::World;
use phi_scene::{apply_scene_command, Camera2D, Camera3D, SceneCommand};

#[test]
fn a_rejected_camera_command_keeps_the_position_and_lens() {
    let mut world = World::new();
    world.insert_resource(Camera2D::default());
    world.insert_resource(Camera3D::default());
    let error = apply_scene_command(
        &mut world,
        SceneCommand::SetCamera2D {
            x: Some(9.0),
            y: None,
            half_height: Some(0.1),
            layers: None,
        },
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("0.5"), "{error}");
    assert_eq!(
        world.get_resource::<Camera2D>().unwrap(),
        &Camera2D::default()
    );
    for value in [14.0, 111.0, f32::NAN] {
        let error = apply_scene_command(
            &mut world,
            SceneCommand::SetCamera3D {
                position: Some([9.0; 3]),
                target: None,
                fov_y_degrees: Some(value),
                layers: None,
            },
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("15") && error.contains("110"), "{error}");
        assert_eq!(
            world.get_resource::<Camera3D>().unwrap(),
            &Camera3D::default()
        );
    }
}
