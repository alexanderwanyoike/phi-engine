use std::fs;
use std::io;
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::data_folder::{create_data_folder, data_folder, remove_entry, write_new_file};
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
        write_new_file(&path, &serde_json::to_vec(self)?, true)
    }

    /// Returns true if a game still uses this session.
    pub fn is_open(&self) -> bool {
        TcpStream::connect_timeout(&self.addr, Duration::from_millis(200)).is_ok()
    }

    /// Removes the session file of the project, if it exists.
    pub fn remove(project_dir: &Path) -> io::Result<()> {
        remove_entry(&data_folder(project_dir).join(SESSION_FILE))
    }

    pub fn load(project_dir: &Path) -> io::Result<Self> {
        let json = fs::read(data_folder(project_dir).join(SESSION_FILE))?;
        Ok(serde_json::from_slice(&json)?)
    }
}
