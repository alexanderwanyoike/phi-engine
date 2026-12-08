use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{AmbientOcclusion, FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D, PostProcessSettings,
};

const WIDTH: u32 = 256;
const HEIGHT: u32 = 144;

fn corner() -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(4.0, 3.0, 5.0),
        target: Vec3::new(-0.5, 0.6, -0.5),
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::rgb(0.6, 0.6, 0.6),
        ground_ambient: Color::rgb(0.6, 0.6, 0.6),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    for (position, scale) in [
        (Vec3::new(0.0, -0.1, 0.0), Vec3::new(5.0, 0.2, 5.0)),
        (Vec3::new(0.0, 1.5, -2.4), Vec3::new(5.0, 3.0, 0.2)),
        (Vec3::new(-2.4, 1.5, 0.0), Vec3::new(0.2, 3.0, 5.0)),
        (Vec3::new(-0.75, 0.5, -0.75), Vec3::ONE),
    ] {
        let entity = world.spawn();
        world.insert_component(
            entity,
            Transform3D::from_xyz(position.x, position.y, position.z).with_scale(scale),
        );
        world.insert_component(
            entity,
            Mesh3D::new(MeshShape3D::Cube, Material3D::pbr(Color::WHITE, 0.0, 0.8)),
        );
    }
    FrameDesc::extract(&world)
}

#[test]
fn full_darkens_contacts_and_each_quality_changes_the_image() {
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Full))
        .expect("Full renderer");
    if renderer.caps().limits.max_storage_textures_per_shader_stage < 5 {
        return;
    }
    let mut frame = corner();
    assert_eq!(frame.graphics.ambient_occlusion, AmbientOcclusion::High);
    let high = renderer.render_to_rgba8(&frame, None).unwrap();
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    let off = renderer.render_to_rgba8(&frame, None).unwrap();
    let darker = off
        .chunks_exact(4)
        .zip(high.chunks_exact(4))
        .filter(|(a, b)| a[0].saturating_sub(b[0]) > 8)
        .count();
    assert!(darker > 100, "only {darker} darker pixels");
    let mut images = vec![off.clone(), high];
    for quality in [
        AmbientOcclusion::Low,
        AmbientOcclusion::Medium,
        AmbientOcclusion::Ultra,
    ] {
        frame.graphics.ambient_occlusion = quality;
        let image = renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(
            !images.contains(&image),
            "{quality:?} must change the image"
        );
        images.push(image);
    }
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    assert_eq!(off, renderer.render_to_rgba8(&frame, None).unwrap());
    assert_eq!(renderer.frame_stats().pipelines_made_during_play, 0);
}

#[test]
fn lower_levels_ignore_screen_space_ao() {
    let mut frame = corner();
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard))
        .expect("Standard renderer");
    let standard = renderer.render_to_rgba8(&frame, None).unwrap();
    let mut basic = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    basic.render(&frame, None).unwrap();
    let pixels = basic.rgba().to_vec();
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    assert_eq!(standard, renderer.render_to_rgba8(&frame, None).unwrap());
    basic.render(&frame, None).unwrap();
    assert_eq!(pixels, basic.rgba());
}
