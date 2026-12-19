use phi_asset::{AssetServer, LoadState};
use serde::Serialize;

use crate::SkyFile;

/// The load state of the files of the live sky.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum SkyState {
    Loading,
    Ready,
    Failed { error: String },
}

impl SkyState {
    /// The first failed file gives the state. `None` for the gradient.
    pub fn of(sky: &SkyFile, server: Option<&AssetServer>) -> Option<Self> {
        let paths = sky.asset_paths();
        if paths.is_empty() {
            return None;
        }
        let mut state = Self::Ready;
        for path in &paths {
            match server.and_then(|server| server.state(path)) {
                Some(LoadState::Failed(error)) => {
                    return Some(Self::Failed {
                        error: error.to_string(),
                    })
                }
                Some(LoadState::Ready) => {}
                Some(LoadState::Loading) | None => state = Self::Loading,
            }
        }
        Some(state)
    }
}
