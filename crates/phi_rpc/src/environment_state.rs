use phi_core::World;
use phi_scene::{Environment, Sky, SkyFile, SkyState};
use serde::Serialize;

/// The `environment` of `engine.state`.
#[derive(Serialize)]
pub(crate) struct EnvironmentState {
    #[serde(flatten)]
    lighting: Environment,
    /// `None` when the live sky has no file form, and `sky_state` gives the error.
    sky: Option<SkyFile>,
    sky_state: Option<SkyState>,
}

impl EnvironmentState {
    pub(crate) fn read(world: &World) -> Self {
        let (sky, sky_state) = match Sky::file_of(world) {
            Ok(sky) => {
                let state = SkyState::of(&sky, world.get_resource());
                (Some(sky), state)
            }
            Err(error) => (
                None,
                Some(SkyState::Failed {
                    error: error.to_string(),
                }),
            ),
        };
        Self {
            lighting: world
                .get_resource::<Environment>()
                .copied()
                .unwrap_or_default(),
            sky,
            sky_state,
        }
    }
}
