//! Cross-platform `wgpu` renderer for 2D and 3D scenes with Full HDR and Standard forward paths,
//! bloom, ACES filmic tonemapping, color grading, interface elements and headless PNG capture.

mod camera_2d_desc;
mod camera_3d_desc;
mod device_status;
mod display_patch;
mod display_settings;
mod engine_shaders;
mod extract;
mod frame_desc;
mod frame_limit;
mod frame_limit_error;
mod frame_presentation;
mod frame_stats;
mod frame_stats_overlay;
mod gpu;
#[cfg(not(target_arch = "wasm32"))]
mod gpu_fallback;
mod headless;
mod light_list;
mod mesh_gen;
mod mesh_instance_desc;
mod pass_3d;
mod pipeline_catalog;
mod pipeline_hdr;
mod png_file;
mod point_light_desc;
mod present_mode;
mod readback;
mod render_caps;
mod render_info;
mod render_level;
mod render_plugin;
mod render_settings;
mod sprite_desc;
mod sun_desc;
mod surface_formats;
mod surface_frame;
mod surface_frame_error;
mod ui_frame_desc;
mod ui_overlay_desc;
mod ui_pass;
mod ui_screen_uniform;
mod ui_shape_instance;
mod ui_target;
mod ui_text;
mod ui_text_error;
mod window_mode;
mod windowed;
mod with_frame;

pub use camera_2d_desc::Camera2DDesc;
pub use camera_3d_desc::Camera3DDesc;
pub use display_patch::DisplayPatch;
pub use display_settings::DisplaySettings;
pub use frame_desc::FrameDesc;
pub use frame_limit::FrameLimit;
pub use frame_limit_error::FrameLimitError;
pub use frame_presentation::FramePresentation;
pub use frame_stats::FrameStats;
pub use frame_stats_overlay::FrameStatsOverlay;
pub use headless::HeadlessRenderer;
pub use light_list::{LightList, MAX_FRAME_POINT_LIGHTS, MAX_MESH_POINT_LIGHTS};
pub use mesh_instance_desc::MeshInstanceDesc;
pub use pipeline_hdr::HdrPipeline;
pub use point_light_desc::PointLightDesc;
pub use render_caps::RenderCaps;
pub use render_info::RenderInfo;
pub use render_level::{choose_level, Platform, Probe, RenderLevel};
pub use render_plugin::RenderPlugin;
pub use render_settings::{ParseRenderPreferenceError, RenderPreference, RenderSettings};
pub use sprite_desc::SpriteDesc;
pub use sun_desc::SunDesc;
pub use surface_frame_error::SurfaceFrameError;
pub use ui_frame_desc::UiFrameDesc;
pub use ui_overlay_desc::UiOverlayDesc;
pub use window_mode::WindowMode;
pub use windowed::WindowedRenderer;
pub use with_frame::{with_current_frame, with_frame};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("primary GPU backend failed: {primary}; OpenGL failed: {standard}")]
    BackendFallback {
        primary: Box<RenderError>,
        standard: Box<RenderError>,
    },
    #[error("GPU device lost: {0}")]
    DeviceLost(String),
    #[error("GPU validation error: {0}")]
    GpuValidation(String),
    #[error("internal GPU error: {0}")]
    GpuInternal(String),
    #[error("GPU is out of memory: {0}")]
    GpuOutOfMemory(String),
    #[error("the Basic CPU renderer is not available yet")]
    BasicNotAvailable,
    #[error("no compatible GPU adapter found")]
    NoAdapter,
    #[error("failed to request GPU device: {0}")]
    RequestDevice(#[from] wgpu::RequestDeviceError),
    #[error("the window surface gave no frame: {0}")]
    NoSurfaceFrame(#[from] SurfaceFrameError),
    #[error("failed to create surface: {0}")]
    CreateSurface(#[from] wgpu::CreateSurfaceError),
    #[error("failed to configure the window surface: {0}")]
    SurfaceConfiguration(#[source] Box<RenderError>),
    #[error("the GPU adapter cannot draw to the window surface")]
    UnsupportedSurface,
    #[error("failed to save image: {0}")]
    Image(#[from] image::ImageError),
    #[error("GPU readback failed")]
    ReadbackFailed,
    #[error("the GPU did not finish the work: {0}")]
    Poll(#[from] wgpu::PollError),
    #[error("cannot read the mapped GPU buffer: {0}")]
    MapRange(#[from] wgpu::MapRangeError),
    #[error("the GPU readback needs a frame with 8-bit RGBA or BGRA pixels, not {0:?}")]
    ReadbackFormat(wgpu::TextureFormat),
}

#[cfg(test)]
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
            .render_to_rgba8(&FrameDesc::extract(&world), None)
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
        assert!(renderer
            .render_to_png(&FrameDesc::extract(&world), None, &path)
            .is_err());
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
            .render_to_rgba8(&FrameDesc::extract(&world), None)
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
