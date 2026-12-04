use std::path::{Path, PathBuf};

use phi_audio::AudioStats;
use phi_render::HeadlessRenderer;
use phi_script::ScriptRuntime;
use phi_ui::UiViewport;

use crate::desktop_start::run_windowed;
#[cfg(feature = "live_tools")]
use crate::live_tools;
use crate::player_settings::apply_player_settings;
use crate::project::{LoadedProject, ProjectError};
use crate::window::WindowConfig;

#[derive(Debug, Clone, Default)]
// The live_tools feature adds variants.
#[non_exhaustive]
pub enum RunMode {
    /// Opens a game window that only the player controls.
    #[default]
    Windowed,
    /// Opens a game window that other programs can control through `phi rpc`.
    #[cfg(feature = "live_tools")]
    WindowedWithRpc,
    Screenshot {
        output_path: PathBuf,
        frames: u32,
        /// The width and height of the picture. `None` uses the window size of the project.
        size: Option<(u32, u32)>,
    },
    #[cfg(feature = "live_tools")]
    McpStdio,
}

/// Initializes clean stderr logging (keeping stdout 100% pure for `--mcp`).
pub fn init_logging() {
    let _ = tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .try_init();
}

/// Loads and runs a Phi game project directory (`phi.toml` + `scenes/` + `scripts/`).
pub fn run_project(project_dir: impl AsRef<Path>, mode: RunMode) -> Result<(), ProjectError> {
    init_logging();
    let project_dir = project_dir.as_ref();
    let project = LoadedProject::load(project_dir)?;

    match mode {
        #[cfg(feature = "live_tools")]
        RunMode::McpStdio => live_tools::run_mcp_stdio(&project, project_dir)?,
        RunMode::Screenshot {
            output_path,
            frames,
            size,
        } => {
            let WindowConfig {
                title,
                width,
                height,
            } = project.window_config();
            let (width, height) = size.unwrap_or((width, height));
            let mut app = project.build_app(true)?;
            // The scripts lay out their interface for the size of the picture.
            app.world
                .resource_or_default::<UiViewport>()
                .resize(width, height, 1.0);
            app.startup();
            app.step_frames(frames, 1.0 / 60.0);
            if let Some(error) = app
                .world
                .get_resource::<ScriptRuntime>()
                .and_then(|scripts| scripts.first_error().map(str::to_owned))
            {
                return Err(ProjectError::Script(error));
            }

            let mut renderer = HeadlessRenderer::new(width, height)
                .expect("failed to initialize headless renderer");
            renderer
                .render_to_png(&mut app.world, &output_path)
                .expect("failed to render headless screenshot");
            let audio = app
                .world
                .get_resource::<AudioStats>()
                .cloned()
                .unwrap_or_default();
            tracing::info!(
                project = %title,
                path = %output_path.display(),
                width,
                height,
                entities = app.world.entity_count(),
                sounds_triggered = audio.total_played,
                "Rendered headless screenshot"
            );
        }
        RunMode::Windowed => {
            let mut app = project.build_app(false)?;
            apply_player_settings(&mut app.world, &project.manifest.project.name)?;
            run_windowed(app, project.window_config());
        }
        #[cfg(feature = "live_tools")]
        RunMode::WindowedWithRpc => {
            live_tools::run_rpc_window(&project, project_dir, project.window_config())?;
        }
    }

    Ok(())
}
