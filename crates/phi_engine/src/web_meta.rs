use serde::{Deserialize, Serialize};

/// The `[web]` settings of `phi.toml`, for `phi build --web`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WebMeta {
    /// The largest download of the game with gzip, in kilobytes of 1000 bytes.
    pub max_gzip_kb: u64,
}

impl Default for WebMeta {
    /// The limit that the browser games design sets for Lampwarden. The engine is most of
    /// the download, so this limit also suits a small game.
    fn default() -> Self {
        Self { max_gzip_kb: 1500 }
    }
}
