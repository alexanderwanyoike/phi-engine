use phi_core::World;
use phi_render::{FrameStats, GraphicsSettings, Msaa};
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct GraphicsStatus {
    #[serde(flatten)]
    settings: GraphicsSettings,
    msaa4_available: Option<bool>,
    effective_msaa: Option<Msaa>,
}

impl GraphicsStatus {
    pub(crate) fn new(world: &World, settings: GraphicsSettings) -> Self {
        let msaa4_available = world
            .get_resource::<FrameStats>()
            .map(|stats| stats.msaa4_available);
        Self {
            settings,
            msaa4_available,
            effective_msaa: msaa4_available.map(|available| settings.msaa.effective(available)),
        }
    }
}
