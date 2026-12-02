use std::path::{Path, PathBuf};

use phi_audio::AudioStats;
use phi_render::HeadlessRenderer;
use phi_script::ScriptRuntime;

#[cfg(feature = "live_tools")]
use crate::live_tools;
use crate::project::{LoadedProject, ProjectError};
use crate::window::{run_windowed, WindowConfig};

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
    let project = LoadedProject::load(project_dir)?;

    match mode {
        #[cfg(feature = "live_tools")]
        RunMode::McpStdio => live_tools::run_mcp_stdio(&project)?,
        RunMode::Screenshot {
            output_path,
            frames,
            size,
        } => {
            let mut app = project.build_app(true)?;
            app.startup();
            app.step_frames(frames, 1.0 / 60.0);
            if let Some(error) = app
                .world
                .get_resource::<ScriptRuntime>()
                .and_then(|scripts| scripts.first_error().map(str::to_owned))
            {
                return Err(ProjectError::Script(error));
            }

            let WindowConfig {
                title,
                width,
                height,
            } = window_config(&project);
            let (width, height) = size.unwrap_or((width, height));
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
            let app = project.build_app(false)?;
            run_windowed(app, window_config(&project));
        }
        #[cfg(feature = "live_tools")]
        RunMode::WindowedWithRpc => {
            live_tools::run_rpc_window(&project, window_config(&project))?;
        }
    }

    Ok(())
}

fn window_config(project: &LoadedProject) -> WindowConfig {
    WindowConfig {
        title: project.manifest.project.name.clone(),
        width: project.manifest.window.width,
        height: project.manifest.window.height,
    }
}
