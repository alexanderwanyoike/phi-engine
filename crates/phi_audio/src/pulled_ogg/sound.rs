//! The resampling loop and the stop fade come from the `StreamingSound` and the
//! `PlaybackStateManager` of kira 0.12.6 (MIT OR Apache-2.0, https://github.com/tesselode/kira).
//! This sound has no decoder thread. It decodes the next packet in `process`.

use std::sync::Arc;

use kira::command::{CommandReader, ValueChangeCommand};
use kira::info::Info;
use kira::sound::{PlaybackState, Sound};
use kira::{interpolate_frame, Decibels, Frame, Parameter, Tween, Value};

use super::frames::Frames;
use super::shared::Shared;
use crate::ogg_decoder::OggStreamError;

/// After the last frame of a one-shot, the window gets zero frames. As in kira, the sound ends
/// when all four frames of the window are zero frames.
const PADDING_AT_THE_END: usize = 4;

pub(super) struct PulledOggSound {
    frames: Frames,
    /// The frame before the current frame, the current frame and the two next frames, for the
    /// 4-point interpolation.
    window: [Frame; 4],
    padding: usize,
    fractional_position: f64,
    volume: Parameter<Decibels>,
    fade: Parameter<Decibels>,
    set_volume: CommandReader<ValueChangeCommand<Decibels>>,
    stop: CommandReader<Tween>,
    shared: Arc<Shared>,
}

impl PulledOggSound {
    pub(super) fn new(
        frames: Frames,
        volume: Decibels,
        set_volume: CommandReader<ValueChangeCommand<Decibels>>,
        stop: CommandReader<Tween>,
        shared: Arc<Shared>,
    ) -> Result<Self, OggStreamError> {
        let mut sound = Self {
            frames,
            window: [Frame::ZERO; 4],
            padding: 0,
            fractional_position: 0.0,
            volume: Parameter::new(Value::Fixed(volume), Decibels::IDENTITY),
            fade: Parameter::new(Value::Fixed(Decibels::IDENTITY), Decibels::IDENTITY),
            set_volume,
            stop,
            shared,
        };
        for slot in 1..4 {
            sound.window[slot] = sound.pull()?;
        }
        Ok(sound)
    }

    fn pull(&mut self) -> Result<Frame, OggStreamError> {
        Ok(self.frames.next()?.unwrap_or_else(|| {
            self.padding += 1;
            Frame::ZERO
        }))
    }

    /// Moves the window one file frame on.
    fn advance(&mut self) {
        self.window.rotate_left(1);
        match self.pull() {
            Ok(frame) => self.window[3] = frame,
            Err(error) => {
                self.shared.stop_at(error);
                return;
            }
        }
        if self.padding >= PADDING_AT_THE_END {
            self.shared.set_state(PlaybackState::Stopped);
        } else {
            self.shared.add_frame();
        }
    }

    fn is_stopped(&self) -> bool {
        self.shared.state() == PlaybackState::Stopped
    }
}

/// kira can drop a sound that did not stop, for example with its track or its manager. As in the
/// kira stream, the handle then reads Stopped, so that the output does not keep the sound.
impl Drop for PulledOggSound {
    fn drop(&mut self) {
        self.shared.set_state(PlaybackState::Stopped);
    }
}

impl Sound for PulledOggSound {
    fn on_start_processing(&mut self) {
        self.volume.read_command(&mut self.set_volume);
        if let Some(tween) = self.stop.read() {
            if !self.is_stopped() {
                self.shared.set_state(PlaybackState::Stopping);
                self.fade.set(Value::Fixed(Decibels::SILENCE), tween);
            }
        }
    }

    fn process(&mut self, out: &mut [Frame], dt: f64, info: &Info) {
        let chunk = dt * out.len() as f64;
        self.volume.update(chunk, info);
        let faded_out = self.fade.update(chunk, info);
        if faded_out && self.shared.state() == PlaybackState::Stopping {
            self.shared.set_state(PlaybackState::Stopped);
        }
        let count = out.len() as f64;
        let rate = f64::from(self.frames.sample_rate());
        for (index, frame) in out.iter_mut().enumerate() {
            if self.is_stopped() {
                *frame = Frame::ZERO;
                continue;
            }
            let time_in_chunk = (index + 1) as f64 / count;
            let volume = self.volume.interpolated_value(time_in_chunk).as_amplitude();
            let fade = self.fade.interpolated_value(time_in_chunk).as_amplitude();
            let [previous, current, next_1, next_2] = self.window;
            let resampled = interpolate_frame(
                previous,
                current,
                next_1,
                next_2,
                self.fractional_position as f32,
            );
            self.fractional_position += rate * dt;
            while self.fractional_position >= 1.0 && !self.is_stopped() {
                self.fractional_position -= 1.0;
                self.advance();
            }
            *frame = resampled * fade * volume;
        }
    }

    fn finished(&self) -> bool {
        self.is_stopped()
    }
}
