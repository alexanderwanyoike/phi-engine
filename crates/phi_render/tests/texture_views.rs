use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_render::FrameDesc;
use phi_scene::{set_parent, KeepTransform, RenderTextureSize, RenderTextures, TextureCamera3D};

#[test]
fn texture_views_take_world_transforms_and_draw_in_camera_order() {
    let mut world = World::new();
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Scale(0.5))].into()).unwrap();
    let target = textures.get("view").unwrap().0;
    world.insert_resource(textures);
    let parent = world.spawn();
    world.insert_component(
        parent,
        Transform3D {
            position: Vec3::new(5.0, 3.0, 2.0),
            rotation: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            ..Default::default()
        },
    );
    let mut spawn = |order, active| -> Entity {
        let entity = world.spawn();
        world.insert_component(
            entity,
            Transform3D {
                position: Vec3::Z,
                ..Default::default()
            },
        );
        world.insert_component(
            entity,
            TextureCamera3D {
                order,
                active,
                ..TextureCamera3D::new(target)
            },
        );
        entity
    };
    let later = spawn(10, true);
    let first = spawn(-1, true);
    let tied = spawn(-1, true);
    spawn(-100, false);
    set_parent(&mut world, first, Some(parent), KeepTransform::Local).unwrap();
    let frame = FrameDesc::extract(&world);
    assert_eq!(
        frame
            .views
            .iter()
            .map(|view| view.entity)
            .collect::<Vec<_>>(),
        [first, tied, later]
    );
    let view = &frame.views[0];
    assert_eq!(view.target, target);
    assert!((view.camera.position - Vec3::new(6.0, 3.0, 2.0)).length() < 0.0001);
    assert!((view.camera.target - view.camera.position + Vec3::X).length() < 0.0001);
    assert!((view.camera.up - Vec3::Y).length() < 0.0001);
    assert_eq!(frame.render_textures.len(), 1);
    assert_eq!(frame.render_textures[0].size, RenderTextureSize::Scale(0.5));
}
