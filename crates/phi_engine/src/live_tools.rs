//! The runs that other programs control: the window with an RPC server, and the MCP mode.

use std::path::Path;

use phi_mcp::McpServer;
use phi_render::headless_capture_size;
use phi_rpc::{GameLock, ProjectFolder, RpcDispatcher, RpcTcpServer};
use phi_ui::UiViewport;

use crate::desktop_start::run_windowed_with_rpc;
use crate::last_saves::finish_last_saves;
use crate::project::{LoadedProject, ProjectError};
use crate::run_options::RunOptions;
use crate::window::WindowConfig;

pub(crate) fn run_mcp_stdio(
    project: &LoadedProject,
    project_dir: &Path,
    options: &RunOptions,
) -> Result<(), ProjectError> {
    let window = &project.manifest.window;
    let (width, height) = headless_capture_size(window.width, window.height);
    let mut app = project.build_headless_app(options)?;
    // MCP has no window to give the size, and its captures have the window size of the project.
    app.world
        .resource_or_default::<UiViewport>()
        .resize(width, height, 1.0);
    app.startup();
    let project_folder = ProjectFolder::new(project_dir);
    let mut mcp = McpServer::new(width, height, project_folder);
    tracing::info!(project = %project.manifest.project.name, "Running project in headless MCP stdio mode");
    let ended = mcp.run_stdio(&mut app);
    finish_last_saves(&mut app.world);
    ended.expect("MCP stdio loop failed");
    Ok(())
}

pub(crate) fn run_rpc_window(
    project: &LoadedProject,
    project_dir: &Path,
    config: WindowConfig,
    options: &RunOptions,
) -> Result<(), ProjectError> {
    let app = project.build_window_app(options)?;
    let (rpc_server, _lock) = start_rpc_server(project_dir, config.width, config.height)?;
    let session = rpc_server.session().clone();
    let result = run_windowed_with_rpc(app, config, rpc_server);
    // The game has closed, so this is not an error of the game.
    if let Err(err) = session.remove_from(project_dir) {
        tracing::warn!(%err, "Could not remove the RPC session file");
    }
    result?;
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
