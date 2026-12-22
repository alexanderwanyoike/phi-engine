use crate::level::Level;

#[derive(Debug)]
pub(crate) struct MixerBus {
    pub(crate) level: Level,
    pub(crate) muted: bool,
}

impl MixerBus {
    pub(crate) fn output(&self) -> f32 {
        if self.muted {
            0.0
        } else {
            self.level.value()
        }
    }
}
