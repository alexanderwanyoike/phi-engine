use serde::{Deserialize, Serialize};

/// The `[web]` settings of `phi.toml`, for `phi build --web`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WebMeta {
    /// The largest download of the game with gzip, in kilobytes of 1000 bytes.
    pub max_gzip_kb: u64,
}

impl Default for WebMeta {
    /// The engine is most of the download, so this limit suits a small game. A game with
    /// more content sets its own limit in `phi.toml`.
    fn default() -> Self {
        Self { max_gzip_kb: 1500 }
    }
}
