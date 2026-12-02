use std::path::{Path, PathBuf};

use phi_audio::AudioStats;
use phi_mcp::McpServer;
use phi_render::HeadlessRenderer;
use phi_rpc::{GameLock, ProjectFolder, RpcDispatcher, RpcTcpServer};
use phi_script::ScriptRuntime;

use crate::project::{LoadedProject, ProjectError};
use crate::window::{run_windowed, WindowConfig};

#[derive(Debug, Clone)]
pub enum RunMode {
    /// Opens a game window. Other programs can control the game only if `rpc` is true.
    Windowed {
        rpc: bool,
    },
    Screenshot {
        output_path: PathBuf,
        frames: u32,
        /// The width and height of the picture. `None` uses the window size of the project.
        size: Option<(u32, u32)>,
    },
    McpStdio,
}

impl Default for RunMode {
    fn default() -> Self {
        Self::Windowed { rpc: false }
    }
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
    let width = project.manifest.window.width;
    let height = project.manifest.window.height;
    let title = project.manifest.project.name.clone();

    match mode {
        RunMode::McpStdio => {
            let mut app = project.build_app(true)?;
            app.startup();
            let project_folder = ProjectFolder::new(&project.root_dir);
            let mut mcp = McpServer::new(width, height, project_folder);
            tracing::info!(project = %title, "Running project in headless MCP stdio mode");
            mcp.run_stdio(&mut app).expect("MCP stdio loop failed");
        }
        RunMode::Screenshot {
            output_path,
            frames,
            size,
        } => {
            let (width, height) = size.unwrap_or((width, height));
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

            let mut renderer = HeadlessRenderer::new(width, height)
                .expect("failed to initialize headless renderer");
            renderer
                .render_to_png(&app.world, &output_path)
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
        RunMode::Windowed { rpc } => {
            let app = project.build_app(false)?;
            let remote_control = rpc
                .then(|| start_rpc_server(&project.root_dir, width, height))
                .transpose()?;
            let session = remote_control
                .as_ref()
                .map(|(server, _)| server.session().clone());
            let (rpc_server, _lock) = remote_control.unzip();
            run_windowed(
                app,
                WindowConfig {
                    title,
                    width,
                    height,
                    rpc_server,
                },
            );
            if let Some(session) = session {
                // The game has closed, so this is not an error of the game.
                if let Err(err) = session.remove_from(&project.root_dir) {
                    tracing::warn!(%err, "Could not remove the RPC session file");
                }
            }
        }
    }

    Ok(())
}

/// Starts the server, and returns it with the lock that the game must hold while it runs.
fn start_rpc_server(
    project_dir: &Path,
    width: u32,
    height: u32,
) -> Result<(RpcTcpServer, GameLock), ProjectError> {
    let lock = GameLock::acquire(project_dir).map_err(ProjectError::Rpc)?;
    // A client must not use the session of a game that stopped while this game starts.
    phi_rpc::RpcSession::remove_old(project_dir).map_err(ProjectError::Rpc)?;
    let dispatcher = RpcDispatcher::new(width, height, ProjectFolder::new(project_dir));
    let server = RpcTcpServer::start(dispatcher).map_err(ProjectError::Rpc)?;
    server
        .session()
        .save(project_dir)
        .map_err(ProjectError::Rpc)?;
    Ok((server, lock))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_game_does_not_replace_a_running_session() {
        let project = std::env::temp_dir().join(format!("phi-second-game-{}", std::process::id()));
        std::fs::create_dir_all(&project).unwrap();
        let first = start_rpc_server(&project, 64, 64).unwrap();
        let second = start_rpc_server(&project, 64, 64);
        assert!(second.is_err(), "the second game replaced the session");
        let saved = phi_rpc::RpcSession::load(&project).unwrap();
        assert_eq!(saved.addr, first.0.session().addr);
        let _ = std::fs::remove_dir_all(&project);
    }

    #[test]
    fn a_second_game_finds_a_busy_game() {
        let project = std::env::temp_dir().join(format!("phi-busy-game-{}", std::process::id()));
        std::fs::create_dir_all(&project).unwrap();
        let first = start_rpc_server(&project, 64, 64).unwrap();
        let addr = phi_rpc::RpcSession::load(&project).unwrap().addr;
        let _waiting: Vec<std::net::TcpStream> = (0..20)
            .map(|_| std::net::TcpStream::connect(addr).unwrap())
            .collect();
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(
            start_rpc_server(&project, 64, 64).is_err(),
            "the second game replaced the session"
        );
        drop(first);
        let _ = std::fs::remove_dir_all(&project);
    }

    #[test]
    fn an_old_session_file_does_not_stop_a_new_game() {
        let project = std::env::temp_dir().join(format!("phi-old-session-{}", std::process::id()));
        std::fs::create_dir_all(&project).unwrap();
        // A different program now uses the port of the old session.
        let other = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let old = phi_rpc::RpcSession {
            addr: other.local_addr().unwrap(),
            token: phi_rpc::RpcToken::generate().unwrap(),
        };
        old.save(&project).unwrap();
        assert!(start_rpc_server(&project, 64, 64).is_ok());
        let _ = std::fs::remove_dir_all(&project);
    }
}
