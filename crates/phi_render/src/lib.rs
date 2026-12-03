//! Cross-platform `wgpu` 2D + 3D HDR rendering pipeline with physically-based 5-level
//! mip-chain bloom, ACES filmic tonemapping, vibrance/saturation grading, interface elements,
//! and headless PNG capture.

#[cfg(feature = "gpu")]
mod gpu;
#[cfg(feature = "gpu")]
mod headless;
mod mesh_gen;
#[cfg(feature = "gpu")]
mod pass_3d;
#[cfg(feature = "gpu")]
mod pipeline_hdr;
#[cfg(feature = "gpu")]
mod png_file;
#[cfg(feature = "gpu")]
mod readback;
pub mod spike;
pub mod spike_cpu;
#[cfg(feature = "gpu")]
mod surface_formats;
#[cfg(feature = "gpu")]
mod ui_pass;
#[cfg(feature = "gpu")]
mod ui_screen_uniform;
#[cfg(feature = "gpu")]
mod ui_shape_instance;
#[cfg(feature = "gpu_text")]
mod ui_text;
#[cfg(all(feature = "gpu", not(feature = "gpu_text")))]
#[path = "ui_text_stub.rs"]
mod ui_text;
#[cfg(feature = "gpu")]
mod ui_text_error;
#[cfg(feature = "gpu")]
mod windowed;

#[cfg(feature = "gpu")]
pub use headless::HeadlessRenderer;
#[cfg(feature = "gpu")]
pub use pipeline_hdr::HdrPipeline;
#[cfg(feature = "gpu")]
pub use windowed::WindowedRenderer;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("no compatible GPU adapter found")]
    NoAdapter,
    #[cfg(feature = "gpu")]
    #[error("failed to request GPU device: {0}")]
    RequestDevice(#[from] wgpu::RequestDeviceError),
    #[cfg(feature = "gpu")]
    #[error("surface error: {0}")]
    Surface(#[from] wgpu::SurfaceError),
    #[cfg(feature = "gpu")]
    #[error("failed to create surface: {0}")]
    CreateSurface(#[from] wgpu::CreateSurfaceError),
    #[error("the CPU renderer cannot draw to the window: {0}")]
    CpuPresent(String),
    #[error("the GPU adapter cannot draw to the window surface")]
    UnsupportedSurface,
    #[error("failed to save image: {0}")]
    Image(#[from] image::ImageError),
    #[error("GPU readback failed")]
    ReadbackFailed,
    #[cfg(feature = "gpu")]
    #[error("the GPU readback needs a frame with 8-bit RGBA or BGRA pixels, not {0:?}")]
    ReadbackFormat(wgpu::TextureFormat),
}

#[cfg(all(test, feature = "gpu"))]
mod tests {
    use super::*;
    use phi_core::{Color, Transform2D, Transform3D, Vec3, World};
    use phi_scene::{
        Camera2D, Camera3D, DirectionalLight, Material3D, Mesh3D, MeshShape3D, PointLight,
        PostProcessSettings, Shape2D, Sprite2D,
    };

    #[test]
    fn headless_2d_hdr_bloom_render_produces_vibrant_pixels() {
        let mut world = World::new();
        world.insert_resource(Camera2D::default());
        world.insert_resource(PostProcessSettings::default());

        let e = world.spawn();
        world.insert_component(e, Transform2D::from_xy(0.0, 0.0).with_scale(2.5, 2.5));
        world.insert_component(e, Sprite2D::neon(Color::NEON_CYAN, 3.2, Shape2D::Circle));

        let mut renderer = HeadlessRenderer::new(320, 180).expect("headless wgpu init");
        let pixels = renderer
            .render_to_rgba8(&mut world)
            .expect("render 2d frame");
        assert_eq!(pixels.len(), 320 * 180 * 4);

        let center_idx = ((90 * 320) + 160) * 4;
        let (r, g, b) = (
            pixels[center_idx],
            pixels[center_idx + 1],
            pixels[center_idx + 2],
        );
        assert!(
            g > 180 && b > 180,
            "expected glowing cyan center, got ({r},{g},{b})"
        );
    }

    #[test]
    fn a_screenshot_is_not_png_data_in_a_file_with_a_different_type() {
        let mut world = World::new();
        world.insert_resource(Camera2D::default());
        world.insert_resource(PostProcessSettings::default());
        let mut renderer = HeadlessRenderer::new(32, 32).expect("headless wgpu init");
        let path = std::env::temp_dir().join(format!("phi-screenshot-{}.jpg", std::process::id()));
        assert!(renderer.render_to_png(&mut world, &path).is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn headless_3d_pbr_bloom_render_produces_lit_scene() {
        let mut world = World::new();
        world.insert_resource(Camera3D {
            position: Vec3::new(0.0, 2.5, 6.0),
            target: Vec3::new(0.0, 0.5, 0.0),
            ..Default::default()
        });
        world.insert_resource(DirectionalLight::default());
        world.insert_resource(PostProcessSettings::default());

        let orb = world.spawn();
        world.insert_component(
            orb,
            Transform3D::from_xyz(0.0, 0.5, 0.0).with_uniform_scale(2.0),
        );
        world.insert_component(
            orb,
            Mesh3D::new(
                MeshShape3D::Sphere,
                Material3D::emissive(Color::NEON_MAGENTA, 3.2),
            ),
        );
        world.insert_component(orb, PointLight::new(Color::NEON_MAGENTA, 8.0, 14.0));

        let mut renderer = HeadlessRenderer::new(320, 180).expect("headless wgpu init");
        let pixels = renderer
            .render_to_rgba8(&mut world)
            .expect("render 3d frame");
        let center_idx = ((90 * 320) + 160) * 4;
        let (r, g, b) = (
            pixels[center_idx],
            pixels[center_idx + 1],
            pixels[center_idx + 2],
        );
        assert!(
            r > 180 && b > 120,
            "expected glowing magenta 3D orb in center, got ({r},{g},{b})"
        );
    }
}
