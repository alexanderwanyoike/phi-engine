use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::devices::KeyCode;
use crate::input_device::InputDevice;

/// Serializable frame input snapshot passed into scripts and RPC diagnostics.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputSnapshot {
    pub actions_pressed: HashMap<String, bool>,
    pub actions_just_pressed: HashMap<String, bool>,
    pub actions_just_released: HashMap<String, bool>,
    pub axes: HashMap<String, f32>,
    pub keys_down: Vec<KeyCode>,
    pub mouse_ndc: [f32; 2],
    pub last_device: InputDevice,
}
