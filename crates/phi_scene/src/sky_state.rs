use phi_asset::{AssetServer, LoadState};
use phi_core::World;
use serde::Serialize;

use crate::{Sky, SkyFile};

/// The state of the live sky.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum SkyState {
    Loading,
    Ready,
    Failed { error: String },
}

impl SkyState {
    /// The state of `sky`, the file form of the `Sky` resource. The first failed file gives the
    /// state, and a ready material of a wrong kind fails. `None` for the gradient.
    pub fn of(sky: &SkyFile, world: &World) -> Option<Self> {
        let state = Self::of_files(sky, world.get_resource())?;
        if matches!(state, Self::Failed { .. }) {
            return Some(state);
        }
        // A command sets a material that still loads, so the kind check waits until now. It
        // needs only the material file, not the images of the params.
        Some(
            match world
                .get_resource::<Sky>()
                .map(|sky| sky.check_when_ready(world))
            {
                Some(Err(error)) => Self::Failed {
                    error: error.to_string(),
                },
                _ => state,
            },
        )
    }

    fn of_files(sky: &SkyFile, server: Option<&AssetServer>) -> Option<Self> {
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
