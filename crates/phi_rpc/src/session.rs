use std::fs;
use std::io;
use std::net::SocketAddr;
use std::path::Path;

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

    /// Removes the session file of the project if it is the file of this session. A different game
    /// can use the file now.
    pub fn remove_from(&self, project_dir: &Path) -> io::Result<()> {
        match Self::load(project_dir) {
            Ok(saved) if saved.addr == self.addr && saved.token.matches_token(&self.token) => {
                remove_entry(&data_folder(project_dir).join(SESSION_FILE))
            }
            Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
            _ => Ok(()),
        }
    }

    /// Removes an old session file. Only the game that holds the lock may do this.
    pub fn remove_old(project_dir: &Path) -> io::Result<()> {
        remove_entry(&data_folder(project_dir).join(SESSION_FILE))
    }

    pub fn load(project_dir: &Path) -> io::Result<Self> {
        let json = fs::read(data_folder(project_dir).join(SESSION_FILE))?;
        Ok(serde_json::from_slice(&json)?)
    }
}
