use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_scene::{Camera3D, Material3D, Mesh3D, MeshShape3D, MeshSource3D};

use super::visibility_tests::prepare;
use super::HeadlessRenderer;
use crate::frustum::Frustum;
use crate::mesh_store::MeshStore;

const SHAPES: [MeshShape3D; 5] = [
    MeshShape3D::Pyramid,
    MeshShape3D::Cube,
    MeshShape3D::Cylinder,
    MeshShape3D::Plane,
    MeshShape3D::Sphere,
];

/// Each shape in front of the camera, and each shape behind it. The two lists alternate in the
/// frame.
fn shapes() -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::ZERO,
        target: Vec3::NEG_Z,
        ..Default::default()
    });
    for (index, shape) in SHAPES.into_iter().enumerate() {
        for z in [-8.0, 8.0] {
            let entity = world.spawn();
            world.insert_component(
                entity,
                Transform3D {
                    position: Vec3::new(index as f32 - 2.0, 0.0, z),
                    ..Default::default()
                },
            );
            world.insert_component(
                entity,
                Mesh3D::new(shape, Material3D::emissive(Color::WHITE, 1.0)),
            );
        }
    }
    FrameDesc::extract(&world)
}

#[test]
fn opaque_groups_draw_in_the_order_that_the_frame_gives_them_each_time() {
    let renderer = HeadlessRenderer::new_with_level(16, 16, Some(RenderLevel::Standard)).unwrap();
    let store = MeshStore::new(&renderer.device);
    let frame = shapes();
    let camera = frame.camera_3d;
    let mut reverse = camera;
    reverse.target = Vec3::Z;
    let behind = crate::shadow_view::ShadowView {
        frustum: Frustum::new(reverse.view_projection(1.0)),
        casters: phi_scene::LayerMask::ALL,
    };
    let in_order = SHAPES.map(MeshSource3D::Shape);

    for _ in 0..8 {
        let batches = prepare(
            &frame,
            &store,
            camera.projection(1.0),
            std::slice::from_ref(&behind),
        );
        let order = |visible: bool| -> Vec<MeshSource3D> {
            batches
                .ranges
                .iter()
                .filter(|range| range.pass.visible == visible)
                .map(|range| range.mesh)
                .collect()
        };
        assert_eq!(order(true), in_order, "the order of the main view");
        assert_eq!(order(false), in_order, "the order of the shadow view");
    }
}
