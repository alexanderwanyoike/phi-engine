use std::f32::consts::FRAC_PI_2;

use phi_core::{Color, Mat4, Quat, Vec3, World};
use phi_render::{FrameDesc, MeshInstanceDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{AlphaMode, Material3D, MeshShape3D, MeshSource3D};

const SIZE: u32 = 128;

fn frame() -> FrameDesc {
    let mut frame = FrameDesc::extract(&World::new());
    frame.camera_3d.position = Vec3::new(0.0, 0.0, 3.0);
    frame.camera_3d.target = Vec3::ZERO;
    frame.camera_3d.up = Vec3::Y;
    frame.environment.sky_zenith = Color::BLACK;
    frame.environment.sky_horizon = Color::BLACK;
    frame.environment.sky_horizon_glow = Color::BLACK;
    frame.environment.sky_ambient = Color::BLACK;
    frame.environment.ground_ambient = Color::BLACK;
    frame.environment.fog_density = 0.0;
    frame.sun.intensity = 0.0;
    frame.post.bloom_enabled = false;
    frame
}

fn layer(color: Color, mode: AlphaMode, alpha: f32, z: f32) -> MeshInstanceDesc {
    MeshInstanceDesc {
        entity: None,
        layer_bit: 1,
        mesh: MeshSource3D::Shape(MeshShape3D::Plane),
        transform: Mat4::from_scale_rotation_translation(
            Vec3::splat(2.0),
            Quat::from_rotation_x(FRAC_PI_2),
            Vec3::new(0.0, 0.0, z),
        ),
        material: Material3D {
            albedo: Color::rgba(0.0, 0.0, 0.0, alpha),
            emissive: color,
            emissive_strength: 1.0,
            alpha_mode: mode,
            ..Material3D::default()
        },
        not_shadow_caster: true,
        not_shadow_receiver: true,
        skin: None,
    }
}

fn center(pixels: &[u8]) -> [u8; 3] {
    let start = ((SIZE / 2 * SIZE + SIZE / 2) * 4) as usize;
    pixels[start..start + 3].try_into().unwrap()
}

fn check_alpha(mut capture: impl FnMut(&FrameDesc) -> Vec<u8>, level: RenderLevel) {
    let mut frame = frame();
    let mut mask = layer(Color::rgb(1.0, 0.0, 0.0), AlphaMode::Mask, 0.25, 0.0);
    let transform = mask.transform;
    mask.transform = Mat4::from_translation(Vec3::new(1000.0, 0.0, 0.0));
    frame.meshes.push(mask);
    let empty = center(&capture(&frame));
    frame.meshes[0].transform = transform;
    assert_eq!(center(&capture(&frame)), empty, "{level:?} masked out");
    frame.meshes[0].material.albedo.a = 0.75;
    let opaque = center(&capture(&frame));
    assert!(opaque[0] > empty[0] + 40, "{level:?} masked in");

    frame.meshes = vec![
        layer(Color::rgb(1.0, 0.0, 0.0), AlphaMode::Blend, 0.5, 0.4),
        layer(Color::rgb(0.0, 1.0, 0.0), AlphaMode::Blend, 0.5, 0.0),
        layer(Color::rgb(0.0, 0.0, 1.0), AlphaMode::Opaque, 0.0, -0.4),
    ];
    let blended = center(&capture(&frame));
    frame.meshes.reverse();
    assert_eq!(center(&capture(&frame)), blended, "{level:?} depth order");
    if level == RenderLevel::Basic {
        assert_eq!(blended, opaque, "Basic draws Blend as opaque");
    } else {
        assert!(
            blended[0] > blended[1] && blended[1] > 20 && blended[2] > 20,
            "{level:?} {blended:?}"
        );
        assert!(blended[0] < opaque[0], "{level:?} alpha changes the color");
    }

    let mut back = layer(Color::rgb(1.0, 0.0, 0.0), AlphaMode::Opaque, 1.0, 0.0);
    back.transform = Mat4::from_scale_rotation_translation(
        Vec3::splat(2.0),
        Quat::from_rotation_x(-FRAC_PI_2),
        Vec3::ZERO,
    );
    frame.meshes = vec![back];
    assert_eq!(center(&capture(&frame)), empty, "{level:?} back face");
    frame.meshes[0].material.double_sided = true;
    assert_eq!(center(&capture(&frame)), opaque, "{level:?} double sided");
    frame.meshes[0].material.double_sided = false;
    frame.meshes[0].transform = Mat4::from_scale_rotation_translation(
        Vec3::new(-2.0, 2.0, 2.0),
        Quat::from_rotation_x(FRAC_PI_2),
        Vec3::ZERO,
    );
    assert_eq!(center(&capture(&frame)), opaque, "{level:?} negative scale");
}

#[test]
fn alpha_modes_and_back_faces_on_full() {
    let mut renderer =
        HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Full)).unwrap();
    check_alpha(
        |frame| renderer.render_to_rgba8(frame, None).unwrap(),
        RenderLevel::Full,
    );
}

#[test]
fn alpha_modes_and_back_faces_on_standard() {
    let mut renderer =
        HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Standard)).unwrap();
    check_alpha(
        |frame| renderer.render_to_rgba8(frame, None).unwrap(),
        RenderLevel::Standard,
    );
}

#[test]
fn alpha_modes_and_back_faces_on_basic() {
    let mut renderer = phi_render_cpu::CpuRenderer::new(SIZE, SIZE).unwrap();
    check_alpha(
        |frame| {
            renderer.render(frame, None).unwrap();
            renderer.rgba().to_vec()
        },
        RenderLevel::Basic,
    );
}
