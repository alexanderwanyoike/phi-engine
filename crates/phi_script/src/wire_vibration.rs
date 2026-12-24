use phi_core::World;
use phi_input::{Vibration, VibrationStatus, VibrationStrength};
use serde::Serialize;

/// The vibration in the step data. A script reads it as `Input.vibration` and
/// `Settings.vibration`.
#[derive(Debug, Serialize)]
pub(crate) struct WireVibration {
    pub(crate) status: VibrationStatus,
    pub(crate) strength: f32,
}

impl WireVibration {
    pub(crate) fn of(world: &World) -> Self {
        world
            .get_resource::<Vibration>()
            .map_or_else(Self::default, |vibration| Self {
                status: vibration.status(),
                strength: vibration.strength().get(),
            })
    }
}

impl Default for WireVibration {
    fn default() -> Self {
        Self {
            status: VibrationStatus::default(),
            strength: VibrationStrength::default().get(),
        }
    }
}
