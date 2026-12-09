use std::collections::{BTreeMap, HashMap};

use phi_core::World;
use serde::Serialize;

use crate::button_record::ButtonRecord;
use crate::devices::KeyCode;
use crate::input_device::InputDevice;
use crate::{Cursor, CursorMode, CursorState, InputPhase, InputState};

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
    pub cursor_mode: CursorMode,
    pub cursor_state: CursorState,
    pub last_device: InputDevice,
}

impl InputSnapshot {
    /// Reads the input and the cursor resources of the game in the selected phase.
    pub fn of(world: &World, phase: InputPhase) -> Self {
        let mut snapshot = world
            .get_resource::<InputState>()
            .map(|input| input.snapshot(phase))
            .unwrap_or_default();
        if let Some(cursor) = world.get_resource::<Cursor>() {
            snapshot.cursor_mode = cursor.mode();
            snapshot.cursor_state = cursor.state();
        }
        snapshot
    }
}
