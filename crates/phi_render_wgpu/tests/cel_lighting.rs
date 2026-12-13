mod common;

use common::Picture;
use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, GraphicsPatch, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{Camera3D, Material3D, Mesh3D, MeshShape3D, PostProcessSettings};

#[test]
fn sun_angles_form_bands_only_when_cel_lighting_is_enabled() {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let cube = world.spawn();
    world.insert_component(cube, Transform3D::default());
    world.insert_component(
        cube,
        Mesh3D::new(MeshShape3D::Cube, Material3D::pbr(Color::WHITE, 0.0, 1.0)),
    );

    for level in [None, Some(RenderLevel::Standard)] {
        let mut renderer = HeadlessRenderer::new_with_level(64, 64, level).unwrap();
        let mut frame = FrameDesc::extract(&world);
        let mut sample = |frame: &mut FrameDesc, incidence: f32| {
            frame.sun.direction = Vec3::new((1.0 - incidence * incidence).sqrt(), 0.0, -incidence);
            Picture {
                width: 64,
                pixels: renderer.render_to_rgba8(frame, None).unwrap(),
            }
            .rgb(32, 32)[0]
        };
        let pbr = sample(&mut frame, 0.4);
        assert!(sample(&mut frame, 0.9) > pbr);

        let enable: GraphicsPatch = serde_json::from_str(r#"{"cel_lighting":true}"#).unwrap();
        enable.apply(&mut frame.graphics);
        let lit = sample(&mut frame, 0.4);
        assert_eq!(sample(&mut frame, 0.9), lit);
        assert!(sample(&mut frame, 0.1) < lit);
    }
}
