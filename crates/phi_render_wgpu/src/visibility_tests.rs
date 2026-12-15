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

fn prepare(frame: &FrameDesc, store: &MeshStore, projection: CameraProjection) -> MeshBatches {
    MeshBatches::prepare(
        frame,
        store,
        projection,
        &LightList::for_frame(frame),
        &mut SkinningWarnings::default(),
        MeshViewFilter {
            mask: frame.camera_3d.layer_mask,
            include_shadow_casters: false,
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
    let texture = prepare(&frame, &store, reverse.projection(1.0));
    assert_eq!(texture.instances.len(), 1);
    let camera = prepare(&frame, &store, main.projection(1.0));
    assert!(
        camera.ranges.is_empty(),
        "the main view drew a mesh behind it"
    );
    assert!(camera.instances.is_empty());
}
