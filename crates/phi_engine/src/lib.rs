//! Umbrella facade crate for Phi Engine: declarative project loader (`phi.toml`),
//! window host, headless runner, and re-exports of the core kernel and official plugins.

mod active_renderer;
#[cfg(not(target_arch = "wasm32"))]
mod asset_files;
mod asset_files_check;
#[cfg(any(target_arch = "wasm32", test))]
mod browser_audio;
#[cfg(not(target_arch = "wasm32"))]
mod cursor_grab;
#[cfg(not(target_arch = "wasm32"))]
mod desktop_display;
#[cfg(not(target_arch = "wasm32"))]
mod desktop_listener;
#[cfg(not(target_arch = "wasm32"))]
mod desktop_start;
mod display_clock;
#[cfg(target_arch = "wasm32")]
mod fetch_reader;
mod focus_pause;
#[cfg(not(target_arch = "wasm32"))]
mod font_files;
mod frame_error_log;
mod frame_error_stops;
#[cfg(not(target_arch = "wasm32"))]
mod frame_pacer;
mod frame_requests;
#[cfg(any(target_arch = "wasm32", test))]
mod fullscreen_sync;
#[cfg(target_arch = "wasm32")]
mod game_control;
#[cfg(not(target_arch = "wasm32"))]
mod game_names;
mod game_state;
mod host_error;
mod host_event;
mod host_listener;
mod key_input;
mod key_map;
mod last_saves;
#[cfg(feature = "live_tools")]
mod live_tools;
mod manifest_error;
mod manifest_field_error;
mod manifest_key;
mod manifest_map;
mod manifest_node;
mod manifest_value;
#[cfg(not(target_arch = "wasm32"))]
mod marker_names;
#[cfg(not(target_arch = "wasm32"))]
mod model_reload_notices;
mod motor_output;
mod mouse_motion;
#[cfg(not(target_arch = "wasm32"))]
mod names_file;
#[cfg(not(target_arch = "wasm32"))]
mod names_file_report;
#[cfg(not(target_arch = "wasm32"))]
mod names_file_state;
#[cfg(any(target_arch = "wasm32", test))]
mod page_display;
#[cfg(not(target_arch = "wasm32"))]
mod placement_files;
#[cfg(not(target_arch = "wasm32"))]
mod player_files;
mod player_settings;
mod plugins_meta;
#[cfg(any(target_arch = "wasm32", test))]
mod pointer_lock_change;
#[cfg(not(target_arch = "wasm32"))]
mod prefab_files;
mod presentation_clock;
mod project;
mod project_render_settings;
#[cfg(not(target_arch = "wasm32"))]
mod project_sources;
#[cfg(not(target_arch = "wasm32"))]
mod project_watch;
mod quit_requested;
mod render_level_option;
#[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
mod renderer_start;
mod replay_input;
mod request_frame;
#[cfg(not(target_arch = "wasm32"))]
mod rig_files;
#[cfg(feature = "live_tools")]
mod rpc_requests;
#[cfg(not(target_arch = "wasm32"))]
mod run_options;
#[cfg(not(target_arch = "wasm32"))]
mod runner;
#[cfg(not(target_arch = "wasm32"))]
mod scene_files;
#[cfg(not(target_arch = "wasm32"))]
mod script_watch;
#[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
mod test_hook;
#[cfg(target_arch = "wasm32")]
mod user_activation;
mod vibration_clock;
#[cfg(not(target_arch = "wasm32"))]
mod video_mode;
#[cfg(target_arch = "wasm32")]
mod web_asset_wait;
#[cfg(target_arch = "wasm32")]
mod web_fullscreen;
#[cfg(target_arch = "wasm32")]
mod web_listener;
#[cfg(target_arch = "wasm32")]
mod web_pointer_lock;
pub mod web_shader;
#[cfg(target_arch = "wasm32")]
mod web_start;
mod window;
mod window_metrics;
#[cfg(not(target_arch = "wasm32"))]
mod window_mode_now;
#[cfg(not(target_arch = "wasm32"))]
mod window_modes;
mod window_pointer;
#[cfg(not(target_arch = "wasm32"))]
mod window_start;
mod windowed_host;

pub use phi_animation as animation;
pub use phi_asset as asset;
pub use phi_audio as audio;
pub use phi_cloth as cloth;
pub use phi_core as core;
pub use phi_input as input;
#[cfg(feature = "live_tools")]
pub use phi_mcp as mcp;
#[cfg(feature = "live_tools")]
pub use phi_net as net;
pub use phi_physics as physics;
pub use phi_ragdoll as ragdoll;
#[cfg(any(not(target_arch = "wasm32"), feature = "basic"))]
pub use phi_render_cpu as render_cpu;
#[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
pub use phi_render_wgpu as render_wgpu;

/// The frame interface and the default GPU backend.
pub mod render {
    pub use phi_render::{
        choose_level, with_current_frame, with_frame, AmbientOcclusion, Camera2DDesc, Camera3DDesc,
        CaptureCallback, Confirm, DisplayChange, DisplayControl, DisplayError, DisplayMode,
        DisplayMonitor, DisplayPatch, DisplaySettings, DisplaySupport, DisplayValues, FrameDesc,
        FrameLimit, FrameLimitError, FramePresentation, FrameRenderer, FrameStats,
        FrameStatsOverlay, GraphicsPatch, GraphicsSettings, InvalidMsaa, InvalidShadowAtlasSize,
        InvalidShadowedLightLimit, MaterialState, MaterialStates, MeshInstanceDesc, Msaa,
        ParseRenderPreferenceError, Platform, PointLightDesc, Probe, RenderAssets, RenderInfo,
        RenderLevel, RenderPlugin, RenderPreference, RenderSettings, RevertReason, RgbaImage,
        ShaderError, ShadowAtlasSize, ShadowQuality, ShadowedLightLimit, SpotCone, SpotLightDesc,
        SpriteDesc, SunDesc, UiFrameDesc, UiOverlayDesc, WindowMode, WindowSize,
        PBR_NEUTRAL_LICENSE, TONY_LUT_LICENSE,
    };
    #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
    pub use phi_render_wgpu::{
        HdrPipeline, HeadlessRenderer, LightList, RenderCaps, RenderError, SurfaceFrameError,
        WindowedRenderer, MAX_FRAME_LIGHTS, MAX_MESH_LIGHTS,
    };
}
#[cfg(feature = "live_tools")]
pub use phi_rpc as rpc;
pub use phi_scene as scene;
pub use phi_script as script;
pub use phi_storage as storage;
pub use phi_ui as ui;

#[cfg(not(target_arch = "wasm32"))]
pub use desktop_start::run_windowed;
#[cfg(target_arch = "wasm32")]
pub use fetch_reader::FetchReader;
#[cfg(target_arch = "wasm32")]
pub use game_control::GameControl;
#[cfg(not(target_arch = "wasm32"))]
pub use game_names::GameNames;
pub use game_state::GameState;
pub use host_error::HostError;
pub use host_listener::HostListener;
pub use manifest_error::ManifestError;
#[cfg(not(target_arch = "wasm32"))]
pub use names_file::{check_names_file, write_names_file, NAMES_FILE};
#[cfg(not(target_arch = "wasm32"))]
pub use names_file_report::NamesFileReport;
#[cfg(not(target_arch = "wasm32"))]
pub use names_file_state::NamesFileState;
pub use plugins_meta::PluginsMeta;
pub use project::{
    LoadedProject, ProjectError, ProjectManifest, ProjectMeta, UiMeta, WindowMeta, MANIFEST_FILE,
};
pub use project_render_settings::ProjectRenderSettings;
#[cfg(not(target_arch = "wasm32"))]
pub use project_sources::ProjectSources;
pub use replay_input::{ReplayInput, ReplayStep};
#[cfg(not(target_arch = "wasm32"))]
pub use run_options::RunOptions;
#[cfg(not(target_arch = "wasm32"))]
pub use runner::{init_logging, run_project, run_project_with_options, RunMode};
#[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
pub use test_hook::{GameStopped, TestHook};
#[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
pub use web_asset_wait::wait_for_browser_frame;
#[cfg(target_arch = "wasm32")]
pub use web_start::start_in_canvas;
#[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
pub use web_start::start_stepped_in_canvas;
pub use window::WindowConfig;

pub mod prelude {
    #[cfg(not(target_arch = "wasm32"))]
    pub use crate::desktop_start::run_windowed;
    pub use crate::project::{LoadedProject, ProjectManifest};
    #[cfg(not(target_arch = "wasm32"))]
    pub use crate::runner::{run_project, RunMode};
    pub use crate::window::WindowConfig;
    pub use phi_audio::{
        apply_audio_command, AudioCommand, AudioOutput, AudioPlugin, AudioStats, FadeSeconds,
        PlaySoundArgs, Sound, SoundFormat, SoundId, SoundIds, Volume,
    };
    pub use phi_core::{
        App, Color, Entity, Mat4, Name, Plugin, Quat, Stage, Tag, Time, Transform2D, Transform3D,
        Vec2, Vec3, World,
    };
    pub use phi_input::{
        AxisConfig, Cursor, CursorMode, CursorState, GamepadAxis, GamepadButton, InputBinding,
        InputMap, InputPhase, InputPlugin, InputSnapshot, InputState, KeyCode, MouseButton,
    };
    #[cfg(feature = "live_tools")]
    pub use phi_mcp::{McpProxy, McpServer};
    #[cfg(feature = "live_tools")]
    pub use phi_net::{NetClient, NetMessage, NetServer, ReplicatedEntity};
    #[cfg(all(feature = "live_tools", not(target_arch = "wasm32")))]
    pub use phi_net::{NetServerPlugin, UdpTransport};
    #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
    pub use phi_render_wgpu::{HeadlessRenderer, WindowedRenderer};
    #[cfg(feature = "live_tools")]
    pub use phi_rpc::{ProjectFolder, RpcClient, RpcDispatcher, RpcSession, RpcTcpServer};
    pub use phi_scene::{
        Camera2D, Camera3D, DirectionalLight, LayerMask, Material3D, MaterialFile, Mesh, Mesh3D,
        MeshFile, MeshFileSource, MeshPath, MeshShape3D, MeshSource3D, Model, NotShadowCaster,
        NotShadowReceiver, PointLight, PostProcessPatch, PostProcessSettings, RenderTextureId,
        RenderTextureSize, RenderTextures, SceneCommand, SceneDocument, ScenePlugin,
        ScriptAttachment, ScriptComponents, ShadowMarkerPatch, Shape2D, SpotLight, Sprite2D,
        TextureFileLink, TextureLink, TextureMapping, TexturePath, Tonemap, ViewLayer,
        ViewLayerNames, ViewLayerSelection,
    };
    pub use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use crate::project::LoadedProject;
    use phi_asset::{AssetPath, AssetServer};
    use phi_audio::{AudioStats, Sound};
    use phi_core::{Tag, Transform2D, Transform3D};
    use phi_input::InputState;

    #[test]
    fn the_prelude_sends_an_audio_command_to_the_mixer() {
        use crate::prelude::*;

        let mut app = App::new();
        app.add_plugin(AudioPlugin { headless: true });
        let bus = phi_audio::BusName::new("music").unwrap();
        let command = AudioCommand::StopBus {
            bus,
            fade: FadeSeconds::ZERO,
        };
        let error = apply_audio_command(&mut app.world, command).unwrap_err();
        assert!(matches!(error, phi_audio::AudioError::UnknownBus { .. }));
    }

    fn ready_sound(app: &mut phi_core::App, path: &str) {
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        server.load::<Sound>(path).unwrap();
        server
            .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(5))
            .unwrap();
    }

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn neon_survivors_2d_project_loads_runs_oop_components_and_responds_to_input_map() {
        let project = LoadedProject::load(repo_root().join("examples/neon_survivors")).unwrap();
        let mut app = project.build_app(true).unwrap();
        ready_sound(&mut app, "assets/sounds/shoot.wav");
        app.startup();

        app.world
            .get_resource_mut::<InputState>()
            .unwrap()
            .set_synthetic_axis("move_x", 1.0);
        app.world
            .get_resource_mut::<InputState>()
            .unwrap()
            .set_synthetic_action("shoot", true);

        // The player preloads an effect, and the game time stands still until the file is ready.
        phi_asset::step_frames_after_held_loads(&mut app, 45, 1.0 / 60.0).unwrap();

        let rt = app
            .world
            .get_resource::<phi_script::ScriptRuntime>()
            .unwrap();
        assert!(
            rt.last_error().is_none(),
            "script runtime error: {:?}",
            rt.last_error()
        );
        assert!(
            app.world.entity_count() > 10,
            "spawner and projectiles should populate scene"
        );
        // The music loop also counts as a play, so the last sound must be an effect.
        let stats = app.world.get_resource::<AudioStats>().unwrap();
        assert!(
            stats
                .last_sound
                .as_deref()
                .is_some_and(|path| path.starts_with("assets/sounds/")),
            "shooting and combat should trigger audio events: {:?}",
            stats.last_sound
        );
        let player_moved = app
            .world
            .query::<Transform2D>()
            .iter()
            .any(|(_, t)| t.position.x > 1.0);
        assert!(
            player_moved,
            "player should move via data-driven move_x axis"
        );
    }

    #[test]
    fn crystal_runner_3d_project_loads_runs_3d_physics_and_jump_action() {
        let project = LoadedProject::load(repo_root().join("examples/crystal_runner_3d")).unwrap();
        let mut app = project.build_app(true).unwrap();
        ready_sound(&mut app, "assets/sounds/jump.wav");
        app.startup();

        // Trigger jump + forward movement through the game's own phi.toml InputMap
        app.world
            .get_resource_mut::<InputState>()
            .unwrap()
            .set_synthetic_action("jump", true);
        app.world
            .get_resource_mut::<InputState>()
            .unwrap()
            .set_synthetic_axis("move_z", -1.0);

        app.step_frames(15, 1.0 / 60.0);

        let rt = app
            .world
            .get_resource::<phi_script::ScriptRuntime>()
            .unwrap();
        assert!(
            rt.last_error().is_none(),
            "script runtime error: {:?}",
            rt.last_error()
        );
        // The scene also has its floor and its grid lines, so count only the spawned tags.
        let spawned = app
            .world
            .query::<Tag>()
            .iter()
            .filter(|(_, tag)| matches!(tag.0.as_str(), "scenery" | "shard" | "hazard"))
            .count();
        assert!(
            spawned > 12,
            "3D arena manager should spawn pillars, shards, and sentinels"
        );
        assert!(
            app.world.get_resource::<AudioStats>().unwrap().total_played > 0,
            "jumping should trigger jump audio event"
        );
        let jumped = app
            .world
            .query::<Transform3D>()
            .iter()
            .any(|(_, t)| t.position.y > 1.8 && t.position.z < 3.5);
        assert!(jumped, "hovercraft should jump and accelerate in 3D");
    }
}
