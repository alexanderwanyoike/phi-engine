use phi_core::World;
use phi_render::{MaterialState, MaterialStates};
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
                let state = match SkyState::of(&sky, world) {
                    Some(SkyState::Ready) => Some(render_state(&sky, world)),
                    state => state,
                };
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

/// The renderer gives the shader and param errors of a sky that loaded.
fn render_state(sky: &SkyFile, world: &World) -> SkyState {
    let SkyFile::Material { material, .. } = sky else {
        return SkyState::Ready;
    };
    match world
        .get_resource::<MaterialStates>()
        .and_then(|states| states.get(material.asset_path()))
    {
        Some(MaterialState::Failed(error)) => SkyState::Failed {
            error: error.to_string(),
        },
        _ => SkyState::Ready,
    }
}
