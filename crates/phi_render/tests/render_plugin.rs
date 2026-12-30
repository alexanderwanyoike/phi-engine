//! The extract step in the frame of an app.

use phi_core::{App, Stage, Transform2D};
use phi_render::{FrameDesc, RenderPlugin};
use phi_scene::Sprite2D;
use phi_ui::{
    Element, ElementId, ElementProps, LayerProps, OwnerId, UiDrawList, UiPlugin, UiTree, UiViewport,
};

#[test]
fn each_tick_writes_the_frame_after_the_update_and_the_interface_layout() {
    let mut app = App::new();
    app.add_plugin(UiPlugin).add_plugin(RenderPlugin);
    app.world.insert_resource(UiViewport::new(640, 360, 1.0));
    let sprite = app.world.spawn();
    app.world.insert_component(sprite, Transform2D::default());
    app.world.insert_component(sprite, Sprite2D::default());
    app.add_system(Stage::Update, move |world| {
        if let Some(transform) = world.get_component_mut::<Transform2D>(sprite) {
            transform.position.x += 1.0;
        }
    });
    app.world
        .get_resource_mut::<UiTree>()
        .expect("the plugin adds the tree")
        .insert(
            ElementId(1),
            Element {
                parent: None,
                owner: OwnerId(1),
                props: ElementProps::Layer(LayerProps::default()),
            },
        )
        .expect("a layer is valid");

    app.tick(1.0 / 60.0);

    let frame = app
        .world
        .get_resource::<FrameDesc>()
        .expect("the tick wrote the frame");
    assert_eq!(
        frame.sprites[0].transform.position.x, 1.0,
        "the frame is from before the update"
    );
    let draw_list = app.world.get_resource::<UiDrawList>().expect("a draw list");
    assert_eq!(draw_list.layers.len(), 1, "no layer to check");
    assert_eq!(
        &frame.ui.draw_list, draw_list,
        "the frame is from before the interface layout"
    );
}

#[test]
fn removing_a_local_transform_removes_the_sprite_from_the_next_frame() {
    use phi_scene::{set_parent, GlobalTransform2D, KeepTransform, ScenePlugin};

    let mut app = App::new();
    let parent = app.world.spawn();
    app.world.insert_component(parent, Transform2D::default());
    app.add_system(Stage::PostUpdate, move |world| {
        world
            .get_component_mut::<Transform2D>(parent)
            .unwrap()
            .position
            .x = 3.0;
    });
    app.add_plugin(ScenePlugin).add_plugin(RenderPlugin);
    let sprite = app.world.spawn();
    app.world.insert_component(sprite, Transform2D::default());
    app.world.insert_component(sprite, Sprite2D::default());
    set_parent(&mut app.world, sprite, Some(parent), KeepTransform::Local).unwrap();
    app.tick(1.0 / 60.0);

    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    assert_eq!(frame.sprites.len(), 1);
    assert_eq!(frame.sprites[0].transform.position.x, 3.0);

    app.world.remove_component::<Transform2D>(sprite);
    app.tick(1.0 / 60.0);

    assert!(app
        .world
        .get_component::<GlobalTransform2D>(sprite)
        .is_none());
    assert!(app
        .world
        .get_resource::<FrameDesc>()
        .unwrap()
        .sprites
        .is_empty());
}

#[test]
fn a_child_mesh_follows_the_interpolated_parent_without_changing_the_world_pose() {
    use phi_core::{Quat, Transform3D, Vec3};
    use phi_scene::{
        set_parent, world_transform_3d, Body, BodyKind, GlobalTransform3D, InterpolatedPose3D,
        KeepTransform, Material3D, Mesh3D, MeshShape3D, ScenePlugin,
    };

    let mut app = App::new();
    app.add_plugin(ScenePlugin).add_plugin(RenderPlugin);
    let parent = app.world.spawn();
    let current = Transform3D::from_xyz(8.0, 0.0, 0.0)
        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
    let mut pose = InterpolatedPose3D::new(Transform3D::default());
    pose.advance(current, true);
    app.world.insert_component(parent, current);
    app.world.insert_component(
        parent,
        Body {
            kind: BodyKind::Dynamic,
            ..Default::default()
        },
    );
    app.world.insert_component(parent, pose);
    let child = app.world.spawn();
    let child_local = Transform3D::from_xyz(2.0, 0.0, 0.0);
    app.world.insert_component(child, child_local);
    app.world
        .insert_component(child, Mesh3D::new(MeshShape3D::Cube, Material3D::default()));
    set_parent(&mut app.world, child, Some(parent), KeepTransform::Local).unwrap();

    app.tick(1.0 / 120.0);

    let expected = pose.transform(0.5, current.scale).matrix() * child_local.matrix();
    let authoritative = current.matrix() * child_local.matrix();
    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    assert!(frame.meshes[0].transform.abs_diff_eq(expected, 1e-5));
    assert!(FrameDesc::extract(&app.world).meshes[0]
        .transform
        .abs_diff_eq(expected, 1e-5));
    assert!(phi_core::Mat4::from(
        app.world
            .get_component::<GlobalTransform3D>(child)
            .unwrap()
            .0
    )
    .abs_diff_eq(expected, 1e-5));
    assert!(
        phi_core::Mat4::from(world_transform_3d(&app.world, child).unwrap().0)
            .abs_diff_eq(authoritative, 1e-5)
    );
    assert_eq!(
        app.world
            .get_component::<Transform3D>(parent)
            .unwrap()
            .position,
        Vec3::new(8.0, 0.0, 0.0)
    );
}

#[test]
fn a_child_sprite_preserves_z_and_follows_the_shortest_blended_parent_rotation() {
    use phi_core::{Transform2D, Vec2};
    use phi_scene::{
        set_parent, world_transform_2d, Body, BodyKind, GlobalTransform2D, InterpolatedPose2D,
        KeepTransform, PhysicsInterpolationEnabled, ScenePlugin, Sprite2D,
    };

    let mut app = App::new();
    app.add_plugin(ScenePlugin).add_plugin(RenderPlugin);
    let parent = app.world.spawn();
    let previous = Transform2D::from_xy(0.0, 0.0)
        .with_rotation(170.0_f32.to_radians())
        .with_z(3.0);
    let current = Transform2D::from_xy(8.0, 0.0)
        .with_rotation(-170.0_f32.to_radians())
        .with_z(3.0);
    let mut pose = InterpolatedPose2D::new(previous);
    pose.advance(current, true);
    app.world.insert_component(parent, current);
    app.world.insert_component(parent, pose);
    app.world.insert_component(
        parent,
        Body {
            kind: BodyKind::Kinematic,
            ..Body::default()
        },
    );
    let child = app.world.spawn();
    app.world
        .insert_component(child, Transform2D::from_xy(2.0, 0.0).with_z(4.0));
    app.world.insert_component(child, Sprite2D::default());
    set_parent(&mut app.world, child, Some(parent), KeepTransform::Local).unwrap();

    app.tick(1.0 / 120.0);

    let sprite = &app.world.get_resource::<FrameDesc>().unwrap().sprites[0].transform;
    assert!(sprite.position.abs_diff_eq(Vec2::new(2.0, 0.0), 1e-5));
    assert_eq!(sprite.z, 7.0);
    assert!(sprite.scale.abs_diff_eq(Vec2::ONE, 1e-5));
    let global = app.world.get_component::<GlobalTransform2D>(child).unwrap();
    assert!(global.affine.translation.abs_diff_eq(sprite.position, 1e-5));
    let physics = world_transform_2d(&app.world, child).unwrap();
    assert!(physics.affine.translation.abs_diff_eq(
        current.position + Vec2::from_angle(current.rotation) * 2.0,
        1e-5
    ));
    assert_eq!(physics.z, 7.0);

    app.world
        .insert_resource(PhysicsInterpolationEnabled(false));
    app.tick(0.0);
    let cached = &app.world.get_resource::<FrameDesc>().unwrap().sprites[0].transform;
    let fresh = FrameDesc::extract(&app.world);
    assert!(cached
        .position
        .abs_diff_eq(physics.affine.translation, 1e-5));
    assert!(fresh.sprites[0]
        .transform
        .position
        .abs_diff_eq(physics.affine.translation, 1e-5));
    assert_eq!(cached.z, 7.0);
}
