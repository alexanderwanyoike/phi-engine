//! The wgpu backend for the Full and Standard rendering levels.

// The wgpu types are Send only on native targets, so browser GPU resources use Rc.
#[cfg(target_arch = "wasm32")]
type Shared<T> = std::rc::Rc<T>;
#[cfg(not(target_arch = "wasm32"))]
type Shared<T> = std::sync::Arc<T>;

mod ambient_occlusion;
mod camera_2d_resources;
mod debug_line_pass;
mod device_status;
mod engine_shaders;
mod first_seen_groups;
mod fragment_uniform;
mod frame_textures;
mod frustum;
#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
pub mod game_shader;
mod gpu;
#[cfg(not(target_arch = "wasm32"))]
mod gpu_fallback;
mod gpu_skin_buffer;
mod headless;
mod image_texture;
mod joint_buffer;
mod lighting_bindings;
mod local_light_gpu;
mod material_bindings;
#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
mod material_reflection;
mod mesh_draw;
mod mesh_store;
mod particle_batch;
mod particle_draw_group;
mod particle_pass;
mod particle_pipelines;
mod pass_3d;
mod pipeline_hdr;
mod png_file;
mod prepared_particles;
mod present_mode;
mod readback;
mod render_caps;
mod render_error;
mod render_texture_readback;
mod render_texture_targets;
mod sampled_pipeline;
mod scene_mesh_bindings;
mod skin_vertex;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod sky_hook_tests;
mod sky_light;
mod sky_pass;
mod sky_turn;
mod sky_view;
mod soft_edges;
mod sprite_batch;
mod sprite_pass;
mod surface_formats;
mod surface_frame;
mod surface_frame_error;
mod texture_2d_bindings;
mod texture_feedback;
mod texture_store;
mod tonemap_bindings;
mod ui_batch;
mod ui_draw_set;
mod ui_image_pass;
mod ui_images;
mod ui_outline_glyphs;
mod ui_pass;
mod ui_reduced_picture;
mod ui_reduced_text;
mod ui_scene_pass;
mod ui_screen_uniform;
mod ui_shape_instance;
mod ui_site_pass;
mod ui_target;
mod ui_text;
mod ui_text_error;
mod windowed;
mod windowed_frame_renderer;

pub use headless::HeadlessRenderer;
pub use image_texture::{ImageColorSpace, ImageTexture};
pub use phi_render::{LightList, MAX_FRAME_LIGHTS, MAX_MESH_LIGHTS};
pub use pipeline_hdr::HdrPipeline;
pub use png_file::RenderedPng;
pub use render_caps::RenderCaps;
pub use render_error::RenderError;
pub use render_texture_readback::RenderTextureReadback;
pub use surface_frame_error::SurfaceFrameError;
pub use texture_store::TextureStore;
pub use windowed::WindowedRenderer;

#[cfg(test)]
mod tests {
    use super::*;
    use phi_core::{Color, Transform2D, Transform3D, Vec3, World};
    use phi_render::FrameDesc;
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
        const CYAN: Color = Color::rgb(0.08, 0.92, 1.0);
        world.insert_component(
            e,
            Sprite2D {
                shape_half_size: 0.82,
                ..Sprite2D::new(CYAN, 3.2, Shape2D::Circle)
            },
        );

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

        const MAGENTA: Color = Color::rgb(1.0, 0.12, 0.68);
        let orb = world.spawn();
        world.insert_component(
            orb,
            Transform3D::from_xyz(0.0, 0.5, 0.0).with_uniform_scale(2.0),
        );
        world.insert_component(
            orb,
            Mesh3D::new(MeshShape3D::Sphere, Material3D::emissive(MAGENTA, 3.2)),
        );
        world.insert_component(orb, PointLight::new(MAGENTA, 8.0, 14.0));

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

mod point_shadow;
mod shadow_atlas_layout;
mod shadow_pass;
mod shadow_view;
mod shadowed_lights;
mod spot_shadow;
mod sun_projection;

#[cfg(test)]
mod particle_batch_tests;
#[cfg(test)]
mod prepared_particles_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod render_texture_targets_tests;
#[cfg(test)]
mod shadow_atlas_tests;
#[cfg(test)]
mod sprite_batch_tests;
#[cfg(test)]
mod sun_cascade_tests;
#[cfg(test)]
mod sun_projection_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod ui_text_atlas_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod ui_text_edge_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod ui_text_test_capture;

#[cfg(test)]
mod point_shadow_tests;

#[cfg(test)]
mod spot_shadow_tests;
