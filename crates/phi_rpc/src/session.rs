use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::net::SocketAddr;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::data_folder::{create_data_folder, data_folder};
use crate::token::RpcToken;

const SESSION_FILE: &str = "rpc.json";

/// The address and token that a client needs to control one running game.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcSession {
    pub addr: SocketAddr,
    pub token: RpcToken,
}

impl RpcSession {
    /// Saves the session in the project, so that `phi rpc` and the MCP bridge can find it.
    pub fn save(&self, project_dir: &Path) -> io::Result<()> {
        let path = create_data_folder(project_dir)?.join(SESSION_FILE);
        // A new file does not keep the permissions of the old one, and is not a symbolic link.
        match fs::remove_file(&path) {
            Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
            _ => {}
        }
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options.open(path)?.write_all(&serde_json::to_vec(self)?)
    }

    pub fn load(project_dir: &Path) -> io::Result<Self> {
        let json = fs::read(data_folder(project_dir).join(SESSION_FILE))?;
        Ok(serde_json::from_slice(&json)?)
    }
}
