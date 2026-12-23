use phi_core::World;
use phi_input::{Vibration, VibrationStatus};
use serde::Serialize;

/// The vibration in the step data. A script reads it as `Input.vibration`.
#[derive(Debug, Default, Serialize)]
pub(crate) struct WireVibration {
    pub(crate) status: VibrationStatus,
}

impl WireVibration {
    pub(crate) fn of(world: &World) -> Self {
        Self {
            status: world
                .get_resource::<Vibration>()
                .map_or_else(VibrationStatus::default, Vibration::status),
        }
    }
}
