use std::collections::VecDeque;

use crate::logged_pulse::LoggedPulse;

/// The last pulses, oldest first, so that a test or an agent can read them with no gamepad.
#[derive(Debug, Default)]
pub struct PulseLog {
    pulses: VecDeque<LoggedPulse>,
}

impl PulseLog {
    pub const CAPACITY: usize = 256;

    pub fn iter(&self) -> impl Iterator<Item = &LoggedPulse> {
        self.pulses.iter()
    }

    pub(crate) fn push(&mut self, pulse: LoggedPulse) {
        if self.pulses.len() == Self::CAPACITY {
            self.pulses.pop_front();
        }
        self.pulses.push_back(pulse);
    }
}
