use std::path::{Path, PathBuf};

use phi_audio::AudioStats;
use phi_render::{headless_capture_size, with_current_frame, RenderLevel, RenderSettings};
use phi_render_cpu::CpuRenderer;
use phi_render_wgpu::HeadlessRenderer;
use phi_script::ScriptRuntime;
use phi_ui::UiViewport;

use crate::desktop_start::run_windowed;
use crate::last_saves::finish_last_saves;
#[cfg(feature = "live_tools")]
use crate::live_tools;
use crate::project::{LoadedProject, ProjectError};
use crate::run_options::RunOptions;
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
    run_project_with_options(project_dir, mode, &RunOptions::default())
}

/// Runs a project with options that take precedence over its settings.
pub fn run_project_with_options(
    project_dir: impl AsRef<Path>,
    mode: RunMode,
    options: &RunOptions,
) -> Result<(), ProjectError> {
    init_logging();
    let project_dir = project_dir.as_ref();
    let project = LoadedProject::load(project_dir)?;

    match mode {
        #[cfg(feature = "live_tools")]
        RunMode::McpStdio => live_tools::run_mcp_stdio(&project, project_dir, options)?,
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
            let (width, height) = headless_capture_size(width, height);
            let mut app = project.build_headless_app(options)?;
            // The scripts lay out their interface for the size of the picture.
            app.world
                .resource_or_default::<UiViewport>()
                .resize(width, height, 1.0);
            app.startup();
            let stepped = phi_asset::step_frames_after_held_loads(&mut app, frames, 1.0 / 60.0);
            finish_last_saves(&mut app.world);
            stepped.map_err(ProjectError::FrameLoadWait)?;
            if let Some(error) = app
                .world
                .get_resource::<ScriptRuntime>()
                .and_then(|scripts| scripts.first_error().map(str::to_owned))
            {
                return Err(ProjectError::Script(error));
            }

            let forced = app
                .world
                .resource_or_default::<RenderSettings>()
                .level
                .forced();
            let mut gpu = if forced == Some(RenderLevel::Basic) {
                None
            } else {
                match HeadlessRenderer::new_with_level(width, height, forced) {
                    Ok(renderer) => Some(renderer),
                    Err(error) if error.can_fallback_to_cpu() => {
                        tracing::warn!(%error, "GPU unavailable; using Basic for the capture");
                        None
                    }
                    Err(error) => return Err(error.into()),
                }
            };
            with_current_frame(&mut app.world, |frame, fonts| match gpu.as_mut() {
                Some(renderer) => renderer
                    .render_to_png(frame, fonts, &output_path)
                    .map_err(ProjectError::from),
                None => CpuRenderer::new(width, height)?
                    .render_to_png(frame, fonts, &output_path)
                    .map_err(ProjectError::from),
            })?;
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
            let app = project.build_window_app(options)?;
            run_windowed(app, project.window_config())?;
        }
        #[cfg(feature = "live_tools")]
        RunMode::WindowedWithRpc => {
            live_tools::run_rpc_window(&project, project_dir, project.window_config(), options)?;
        }
    }

    Ok(())
}
