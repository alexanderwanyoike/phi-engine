use phi_core::World;
use phi_render::{FrameStats, GraphicsSettings, Msaa};
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct GraphicsStatus {
    #[serde(flatten)]
    settings: GraphicsSettings,
    msaa4_available: Option<bool>,
    effective_msaa: Option<Msaa>,
    effective_fxaa: Option<bool>,
}

impl GraphicsStatus {
    pub(crate) fn new(world: &World, settings: GraphicsSettings) -> Self {
        let stats = world.get_resource::<FrameStats>();
        let msaa4_available = stats.map(|stats| stats.msaa4_available);
        Self {
            settings,
            msaa4_available,
            effective_msaa: msaa4_available.map(|available| settings.msaa.effective(available)),
            effective_fxaa: stats
                .map(|stats| settings.effective_fxaa(stats.level, stats.msaa4_available)),
        }
    }
}
