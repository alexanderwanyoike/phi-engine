use phi_core::{Entity, Quat, Transform3D, Vec3, Vec4, World};
use phi_render::{FrameDesc, TextureView3D, ViewCamera};
use phi_scene::{
    set_parent, ClipPlane, KeepTransform, RenderTextureSize, RenderTextures, TextureCamera3D,
};

fn camera(plane: Option<ClipPlane>) -> (World, Entity) {
    let mut world = World::new();
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(96, 64))].into())
            .unwrap();
    let target = textures.get("view").unwrap().0;
    world.insert_resource(textures);
    let entity = world.spawn();
    world.insert_component(entity, Transform3D::from_xyz(0.0, 0.0, 4.0));
    world.insert_component(
        entity,
        TextureCamera3D {
            clip_plane: plane,
            ..TextureCamera3D::new(target)
        },
    );
    (world, entity)
}

fn three_d(frame: &FrameDesc) -> TextureView3D {
    let ViewCamera::ThreeD(view) = frame.views[0].camera else {
        panic!("expected a 3D view");
    };
    view
}

#[test]
fn a_view_without_a_clip_plane_keeps_the_original_projection() {
    let (world, _) = camera(None);
    let frame = FrameDesc::extract(&world);
    let view = three_d(&frame);
    assert_eq!(view.projection(1.5).unwrap(), view.camera.projection(1.5));
}

#[test]
fn a_world_plane_maps_to_depth_zero_and_keeps_the_opposite_far_corner() {
    let plane = ClipPlane {
        point: Vec3::new(2.0, 2.0, 3.0),
        normal: Vec3::new(-1.0, 0.2, 0.3),
    };
    let (mut world, entity) = camera(Some(plane));
    world.insert_component(entity, Transform3D::default());
    let parent = world.spawn();
    world.insert_component(
        parent,
        Transform3D {
            position: Vec3::new(5.0, 2.0, 3.0),
            rotation: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            ..Default::default()
        },
    );
    set_parent(&mut world, entity, Some(parent), KeepTransform::Local).unwrap();
    let frame = FrameDesc::extract(&world);
    let view = three_d(&frame);

    for aspect in [0.5, 1.5, 2.0] {
        let base = view.camera.projection(aspect);
        let clipped = view.projection(aspect).unwrap();
        let matrix = clipped.view_projection();
        let n = plane.unit_normal().unwrap();
        let on_plane = matrix * plane.point.extend(1.0);
        assert!(
            on_plane.w > 0.0 && on_plane.z.abs() < 0.0001,
            "{on_plane:?}"
        );
        let tangent = n.cross(Vec3::Y).normalize();
        let another = matrix * (plane.point + tangent * 0.4).extend(1.0);
        assert!(another.z.abs() < 0.0001, "{another:?}");
        assert!((matrix * (plane.point + n * 0.1).extend(1.0)).z > 0.0);
        assert!((matrix * (plane.point - n * 0.1).extend(1.0)).z < 0.0);

        let view_normal = base.view.transform_vector3(n);
        let corner = base.projection.inverse()
            * Vec4::new(view_normal.x.signum(), view_normal.y.signum(), 1.0, 1.0);
        let far = clipped.projection * corner;
        assert!((far.z - far.w).abs() < 0.0001, "{far:?}");
        assert!((far.w - 1.0).abs() < 0.0001, "{far:?}");
        let original = base.projection * corner;
        assert!((far.x - original.x).abs() < 0.0001);
        assert!((far.y - original.y).abs() < 0.0001);
    }
}

#[test]
fn a_plane_with_the_camera_on_its_retained_side_does_not_make_a_view() {
    let (world, _) = camera(Some(ClipPlane {
        point: Vec3::new(0.0, 0.0, 5.0),
        normal: Vec3::NEG_Z,
    }));
    assert!(FrameDesc::extract(&world).views.is_empty());
}

#[test]
fn a_plane_beyond_the_far_distance_cannot_make_an_oblique_projection() {
    let (mut world, entity) = camera(Some(ClipPlane {
        point: Vec3::new(0.0, 0.0, -20.0),
        normal: Vec3::NEG_Z,
    }));
    world
        .get_component_mut::<TextureCamera3D>(entity)
        .unwrap()
        .far = 10.0;
    let frame = FrameDesc::extract(&world);
    assert!(three_d(&frame).projection(1.5).is_err());
}

#[test]
fn an_axis_aligned_plane_moves_the_near_distance() {
    let (world, _) = camera(Some(ClipPlane {
        point: Vec3::new(0.0, 0.0, 1.0),
        normal: Vec3::NEG_Z,
    }));
    let frame = FrameDesc::extract(&world);
    let view = three_d(&frame);
    let expected = phi_core::Mat4::perspective_rh(
        view.camera.fov_y_degrees.to_radians(),
        1.5,
        3.0,
        view.camera.far,
    );
    assert!(view
        .projection(1.5)
        .unwrap()
        .projection
        .abs_diff_eq(expected, 0.0001));
}
