//! The backend-independent frame description, extraction and renderer interface.

mod bloom;
mod camera_2d_desc;
mod camera_3d_desc;
mod display_patch;
mod display_settings;
mod extract;
mod frame_desc;
mod frame_limit;
mod frame_limit_error;
mod frame_presentation;
mod frame_renderer;
mod frame_stats;
mod frame_stats_overlay;
mod graphics_patch;
mod graphics_settings;
mod light_list;
mod local_light_desc;
mod mesh_gen;
mod mesh_instance_desc;
mod msaa;
mod pbr_neutral;
mod point_light_desc;
mod render_assets;
mod render_info;
mod render_level;
mod render_plugin;
mod render_settings;
mod shadow_settings;
mod skin_desc;
mod skin_extract;
mod skin_vertices;
mod skinning_error;
mod smooth_normals;
mod spot_cone;
mod spot_light_desc;
mod sprite_desc;
mod sprite_shading;
mod sun_desc;
mod texture_view_extract;
mod tonemap;
mod ui_frame_desc;
mod ui_overlay_desc;
mod view_clip_plane;
mod view_desc;
mod window_mode;
mod with_frame;

pub use bloom::{BLOOM_FILTER_RADIUS, FULL_BLOOM_FIRST_MIP_DIVISOR, FULL_BLOOM_MIP_COUNT};
pub use camera_2d_desc::Camera2DDesc;
pub use camera_3d_desc::{Camera3DDesc, CameraProjection};
pub use display_patch::DisplayPatch;
pub use display_settings::DisplaySettings;
pub use frame_desc::FrameDesc;
pub use frame_limit::FrameLimit;
pub use frame_limit_error::FrameLimitError;
pub use frame_presentation::FramePresentation;
pub use frame_renderer::{
    headless_capture_size, CaptureCallback, FrameRenderer, HEADLESS_CAPTURE_MIN_SIDE,
};
pub use frame_stats::FrameStats;
pub use frame_stats_overlay::FrameStatsOverlay;
pub use graphics_patch::GraphicsPatch;
pub use graphics_settings::{AmbientOcclusion, GraphicsSettings, ShadowQuality};
pub use image::RgbaImage;
pub use light_list::{LightList, MAX_FRAME_LIGHTS, MAX_MESH_LIGHTS};
pub use local_light_desc::LocalLightDesc;
pub use mesh_gen::{generate_primitive, primitive_bounds, MeshData, Vertex3D};
pub use mesh_instance_desc::MeshInstanceDesc;
pub use msaa::{InvalidMsaa, Msaa};
pub use pbr_neutral::pbr_neutral_tonemap;
pub use point_light_desc::PointLightDesc;
pub use render_assets::RenderAssets;
pub use render_info::RenderInfo;
pub use render_level::{choose_level, Platform, Probe, RenderLevel};
pub use render_plugin::RenderPlugin;
pub use render_settings::{ParseRenderPreferenceError, RenderPreference, RenderSettings};
pub use shadow_settings::{
    InvalidShadowAtlasSize, InvalidShadowedLightLimit, ShadowAtlasSize, ShadowedLightLimit,
};
pub use skin_desc::SkinDesc;
pub use skin_vertices::{skin_vertices, SkinnedVertices};
pub use skinning_error::{SkinningError, SkinningWarnings};
pub use spot_cone::SpotCone;
pub use spot_light_desc::SpotLightDesc;
pub use sprite_desc::SpriteDesc;
pub use sprite_shading::{SPRITE_HOT_CORE_EMISSIVE_BOOST, SPRITE_HOT_CORE_SCALE};
pub use sun_desc::SunDesc;
pub use tonemap::{
    map_tone, srgb_byte, PBR_NEUTRAL_LICENSE, TONY_LUT_BYTES, TONY_LUT_LICENSE, TONY_LUT_SIZE,
};
pub use ui_frame_desc::UiFrameDesc;
pub use ui_overlay_desc::UiOverlayDesc;
pub use view_clip_plane::{ClipProjectionError, ViewClipPlane};
pub use view_desc::{RenderTextureDesc, TextureView3D, ViewCamera, ViewDesc};
pub use window_mode::WindowMode;
pub use with_frame::{with_current_frame, with_frame};
