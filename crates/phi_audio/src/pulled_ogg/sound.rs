use std::sync::Arc;

use kira::info::Info;
use kira::sound::Sound;
use kira::Frame;

use super::shared::Shared;

pub(super) struct PulledOggSound {
    pub(super) shared: Arc<Shared>,
}

impl Sound for PulledOggSound {
    fn process(&mut self, out: &mut [Frame], _dt: f64, _info: &Info) {
        out.fill(Frame::ZERO);
    }

    fn finished(&self) -> bool {
        false
    }
}
