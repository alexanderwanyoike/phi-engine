use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{CameraProjection, FrameDesc, LightList, RenderLevel, SkinningWarnings};
use phi_scene::{Camera3D, Material3D, Mesh3D, MeshShape3D};

use super::HeadlessRenderer;
use crate::mesh_draw::{MeshBatches, MeshViewFilter};
use crate::mesh_store::MeshStore;

fn scene() -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::ZERO,
        target: Vec3::NEG_Z,
        ..Default::default()
    });
    let cube = world.spawn();
    world.insert_component(
        cube,
        Transform3D {
            position: Vec3::Z * 5.0,
            ..Default::default()
        },
    );
    world.insert_component(
        cube,
        Mesh3D::new(MeshShape3D::Cube, Material3D::emissive(Color::WHITE, 1.0)),
    );
    FrameDesc::extract(&world)
}

pub(super) fn prepare(
    frame: &FrameDesc,
    store: &MeshStore,
    projection: CameraProjection,
    shadow_views: &[crate::shadow_view::ShadowView],
) -> MeshBatches {
    MeshBatches::prepare(
        frame,
        store,
        projection,
        &LightList::for_frame(frame),
        &mut SkinningWarnings::default(),
        MeshViewFilter {
            bounds: &crate::frustum::Bounds::for_frame(frame, |_| false),
            mask: frame.camera_3d.layer_mask,
            shadow_views,
        },
        |_, _| true,
    )
}

#[test]
fn a_mesh_behind_the_main_camera_still_draws_in_a_reverse_texture_view() {
    let renderer = HeadlessRenderer::new_with_level(16, 16, Some(RenderLevel::Standard)).unwrap();
    let store = MeshStore::new(&renderer.device);
    let frame = scene();
    let main = frame.camera_3d;
    let mut reverse = main;
    reverse.target = Vec3::Z;
    let texture = prepare(&frame, &store, reverse.projection(1.0), &[]);
    assert_eq!(texture.instances.len(), 1);
    let camera = prepare(&frame, &store, main.projection(1.0), &[]);
    assert!(
        camera.ranges.is_empty(),
        "the main view drew a mesh behind it"
    );
    assert!(camera.instances.is_empty());
}

#[test]
fn a_mesh_outside_the_camera_casts_only_in_a_shadow_view_that_contains_it() {
    use crate::frustum::Frustum;
    use crate::shadow_view::ShadowView;
    let renderer = HeadlessRenderer::new_with_level(16, 16, Some(RenderLevel::Standard)).unwrap();
    let store = MeshStore::new(&renderer.device);
    let frame = scene();
    let camera = frame.camera_3d;
    let mut reverse = camera;
    reverse.target = Vec3::Z;
    let view = |frustum| ShadowView {
        frustum,
        casters: phi_scene::LayerMask::ALL,
    };
    let facing = view(Frustum::new(reverse.view_projection(1.0)));
    let away = view(Frustum::new(camera.view_projection(1.0)));
    let with_shadows =
        |views: &[ShadowView]| prepare(&frame, &store, camera.projection(1.0), views);
    let shadow_only = with_shadows(std::slice::from_ref(&facing));
    assert_eq!(shadow_only.ranges.len(), 1);
    assert!(!shadow_only.ranges[0].pass.visible);
    assert!(!shadow_only.ranges[0].casters.is_empty());
    assert!(with_shadows(std::slice::from_ref(&away))
        .instances
        .is_empty());

    let mixed = with_shadows(&[away, facing]);
    assert_eq!(mixed.instances.len(), 1);
    assert!(mixed.ranges[0].shadow_ranges(0).next().is_none());
    assert!(mixed.ranges[0].shadow_ranges(1).eq(std::iter::once(0..1)));
}

#[test]
fn touch_keeps_a_box_on_each_clip_plane_and_rejects_boxes_outside() {
    use crate::frustum::{Bounds, Frustum};
    use phi_core::Mat4;
    let frame = scene();
    let mut mesh = frame.meshes[0];
    let clip = Frustum::new(Mat4::IDENTITY);
    let (min, max) = mesh.bounds(&frame.assets).unwrap();
    for axis in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z] {
        let edge = if axis == -Vec3::Z { 0.0 } else { 1.0 };
        let centre = axis * (edge + (max - min).dot(axis).abs() * 0.5);
        mesh.transform = Mat4::from_translation(centre);
        assert!(clip.touches(&Bounds::of(&mesh, &frame.assets).unwrap()));
        mesh.transform = Mat4::from_translation(centre + axis);
        assert!(!clip.touches(&Bounds::of(&mesh, &frame.assets).unwrap()));
    }
}

#[test]
fn two_layers_of_one_mesh_share_a_draw_and_split_its_shadow_ranges() {
    use crate::frustum::Frustum;
    use crate::shadow_view::ShadowView;
    use phi_scene::{LayerMask, ViewLayerNames, ViewLayerSelection};
    let renderer = HeadlessRenderer::new_with_level(16, 16, Some(RenderLevel::Standard)).unwrap();
    let store = MeshStore::new(&renderer.device);
    let names = ViewLayerNames::new(vec!["fittings".to_owned()]).unwrap();
    let mut frame = scene();
    frame.meshes[0].transform = phi_core::Mat4::from_translation(Vec3::new(-1.0, 0.0, -5.0));
    let mut fitting = frame.meshes[0];
    fitting.transform = phi_core::Mat4::from_translation(Vec3::new(1.0, 0.0, -5.0));
    fitting.layer_bit = names.layer("fittings").unwrap().bit();
    frame.meshes.push(fitting);
    let camera = frame.camera_3d;
    let view = |casters| ShadowView {
        frustum: Frustum::new(camera.view_projection(1.0)),
        casters,
    };
    let default_only = names
        .mask(&ViewLayerSelection::Names(vec!["default".to_owned()]))
        .unwrap();
    let batches = prepare(
        &frame,
        &store,
        camera.projection(1.0),
        &[view(LayerMask::ALL), view(default_only)],
    );
    assert_eq!(batches.ranges.len(), 1, "one instanced draw");
    assert_eq!(batches.instances.len(), 2);
    let ranges = |slot| batches.ranges[0].shadow_ranges(slot).collect::<Vec<_>>();
    assert_eq!(ranges(0), [0..1, 1..2]);
    assert_eq!(ranges(1), [0..1]);
}
