use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use crate::button_record::ButtonRecord;
use crate::devices::KeyCode;
use crate::input_device::InputDevice;

/// The input in the view of one phase, for the step data of the scripts and for RPC.
#[derive(Debug, Clone, Default, Serialize)]
pub struct InputSnapshot {
    /// The number of this fixed step, or of the last fixed step in the frame phase.
    pub step: u64,
    /// A record for each action that was pressed at least once.
    pub actions: BTreeMap<String, ButtonRecord>,
    /// A record for each key that was pressed at least once.
    pub keys: BTreeMap<KeyCode, ButtonRecord>,
    pub axes: HashMap<String, f32>,
    pub mouse_ndc: [f32; 2],
    pub mouse_delta: [f32; 2],
    pub step_mouse_delta: [f32; 2],
    pub last_device: InputDevice,
}
