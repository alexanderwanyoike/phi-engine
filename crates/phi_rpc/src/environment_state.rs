use phi_core::World;
use phi_scene::{Environment, Sky, SkyFile, SkyState};
use serde::Serialize;

/// The `environment` of `engine.state`.
#[derive(Serialize)]
pub(crate) struct EnvironmentState {
    #[serde(flatten)]
    lighting: Environment,
    sky: SkyFile,
    sky_state: Option<SkyState>,
}

impl EnvironmentState {
    pub(crate) fn read(world: &World) -> Result<Self, String> {
        let sky = world
            .get_resource::<Sky>()
            .map(|sky| sky.to_file(world))
            .transpose()
            .map_err(|error| error.to_string())?
            .flatten()
            .unwrap_or(SkyFile::Gradient);
        Ok(Self {
            lighting: world
                .get_resource::<Environment>()
                .copied()
                .unwrap_or_default(),
            sky_state: SkyState::of(&sky, world.get_resource()),
            sky,
        })
    }
}
