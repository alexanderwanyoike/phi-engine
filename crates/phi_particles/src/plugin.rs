use phi_core::{App, Plugin, Stage};

use crate::simulate::simulate_particles;

/// Add it after `ScenePlugin` and before `RenderPlugin`, so that `simulate_particles` runs
/// after `propagate_transforms` and before `extract_frame` in `PostUpdate`.
pub struct ParticlesPlugin;

impl Plugin for ParticlesPlugin {
    fn name(&self) -> &'static str {
        "phi_particles"
    }

    fn build(&self, app: &mut App) {
        app.world.resource_or_default::<crate::ParticleWorld>();
        app.world.resource_or_default::<phi_scene::ParticleDraws>();
        app.add_system(Stage::PostUpdate, simulate_particles);
    }
}
