//! An Ogg that decodes its next packet in the render call of the mixer. The browser has no
//! thread for the decoder of a kira stream, and there the mixer runs on the main thread at the
//! audio callbacks of the page. See ADR 0023.

mod frames;
mod handle;
mod shared;
mod sound;

use std::sync::Arc;

use kira::command::command_writer_and_reader;
use kira::sound::{Sound, SoundData};
use kira::Decibels;

use crate::ogg_decoder::{OggDecoder, OggStreamError};
use frames::Frames;
pub(crate) use handle::PulledOggHandle;
use shared::Shared;
use sound::PulledOggSound;

/// The file bytes of a long Ogg, ready to play as a pulled stream.
pub(crate) struct PulledOggData {
    bytes: Arc<[u8]>,
    volume: Decibels,
    looped: bool,
}

impl PulledOggData {
    pub(crate) fn new(bytes: Arc<[u8]>, volume: Decibels, looped: bool) -> Self {
        Self {
            bytes,
            volume,
            looped,
        }
    }
}

impl SoundData for PulledOggData {
    type Error = OggStreamError;
    type Handle = PulledOggHandle;

    fn into_sound(self) -> Result<(Box<dyn Sound>, PulledOggHandle), OggStreamError> {
        let frames = Frames::new(OggDecoder::new(self.bytes)?, self.looped);
        let (volume, set_volume) = command_writer_and_reader();
        let (stop, read_stop) = command_writer_and_reader();
        let shared = Arc::new(Shared::default());
        let sound = PulledOggSound::new(
            frames,
            self.volume,
            set_volume,
            read_stop,
            Arc::clone(&shared),
        )?;
        let handle = PulledOggHandle {
            volume,
            stop,
            shared,
        };
        Ok((Box::new(sound), handle))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use kira::sound::static_sound::{StaticSoundData, StaticSoundSettings};
    use kira::sound::PlaybackState;
    use kira::track::{TrackBuilder, TrackHandle};
    use kira::{AudioManager, Decibels, Frame, Tween};

    use super::PulledOggData;
    use crate::capture_backend::{capture, CaptureBackend};
    use crate::ogg_decoder::{OggDecoder, OggStreamError};

    const TONE: &[u8] = include_bytes!("../tests/fixtures/tone.ogg");
    /// The frames of the tone, from the length of its last page.
    const TONE_FRAMES: usize = 1103;
    const TONE_RATE: u32 = 22050;

    fn decoded(bytes: &[u8]) -> Vec<Frame> {
        let mut decoder = OggDecoder::new(Arc::from(bytes)).unwrap();
        let mut frames = Vec::new();
        while !decoder.finished() {
            frames.extend(decoder.next_frames().unwrap());
        }
        frames
    }

    fn pairs(frames: &[Frame]) -> Vec<(f32, f32)> {
        frames
            .iter()
            .map(|frame| (frame.left, frame.right))
            .collect()
    }

    fn manager(sample_rate: u32) -> (AudioManager<CaptureBackend>, TrackHandle) {
        let mut manager = capture(sample_rate);
        let track = manager.add_sub_track(TrackBuilder::new()).unwrap();
        (manager, track)
    }

    fn pulled(volume: f32, looped: bool) -> PulledOggData {
        PulledOggData::new(Arc::from(TONE), Decibels(volume), looped)
    }

    /// The same frames as a kira static sound, the reference for the mix of a pulled Ogg.
    fn static_tone(volume: f32, looped: bool) -> StaticSoundData {
        let data = StaticSoundData {
            sample_rate: TONE_RATE,
            frames: decoded(TONE).into(),
            settings: StaticSoundSettings::default(),
            slice: None,
        }
        .volume(Decibels(volume));
        if looped {
            data.loop_region(..)
        } else {
            data
        }
    }

    #[test]
    fn a_one_shot_gives_the_frames_of_the_file_and_then_ends() {
        let (mut manager, mut track) = manager(TONE_RATE);
        let handle = track.play(pulled(0.0, false)).unwrap();
        let frames = manager.backend_mut().frames(TONE_FRAMES + 64);
        assert_eq!(frames[..TONE_FRAMES], pairs(&decoded(TONE))[..]);
        assert!(frames[TONE_FRAMES..]
            .iter()
            .all(|&frame| frame == (0.0, 0.0)));
        assert_eq!(handle.state(), PlaybackState::Stopped);
        assert_eq!(handle.frames(), TONE_FRAMES as u64);
    }

    #[test]
    fn a_loop_starts_the_file_again_after_its_last_frame_with_no_gap() {
        let (mut manager, mut track) = manager(TONE_RATE);
        let handle = track.play(pulled(0.0, true)).unwrap();
        let frames = manager.backend_mut().frames(3 * TONE_FRAMES);
        let file = pairs(&decoded(TONE));
        for pass in frames.chunks(TONE_FRAMES) {
            assert_eq!(pass, &file[..]);
        }
        assert_eq!(handle.state(), PlaybackState::Playing);
        assert_eq!(handle.frames(), 3 * TONE_FRAMES as u64);
    }

    enum Change {
        None,
        Volume(f32),
        Stop,
    }

    /// Plays the pulled Ogg and the static sound of the same frames on two managers, makes the
    /// same change to both after 300 frames, and compares the two mixes.
    fn assert_same_mix_as_the_static_sound(
        output_rate: u32,
        volume: f32,
        looped: bool,
        change: Change,
    ) {
        let (mut pulled_manager, mut pulled_track) = manager(output_rate);
        let (mut static_manager, mut static_track) = manager(output_rate);
        let mut pulled_handle = pulled_track.play(pulled(volume, looped)).unwrap();
        let mut static_handle = static_track.play(static_tone(volume, looped)).unwrap();
        let first = 300;
        assert_eq!(
            pulled_manager.backend_mut().frames(first),
            static_manager.backend_mut().frames(first)
        );
        match change {
            Change::None => {}
            Change::Volume(decibels) => {
                pulled_handle.set_volume(Decibels(decibels), Tween::default());
                static_handle.set_volume(Decibels(decibels), Tween::default());
            }
            Change::Stop => {
                pulled_handle.stop(Tween::default());
                static_handle.stop(Tween::default());
            }
        }
        let rest = 3 * TONE_FRAMES;
        assert_eq!(
            pulled_manager.backend_mut().frames(rest),
            static_manager.backend_mut().frames(rest)
        );
        assert_eq!(pulled_handle.state(), static_handle.state());
    }

    #[test]
    fn the_pulled_ogg_mixes_as_the_static_sound_of_its_frames() {
        assert_same_mix_as_the_static_sound(TONE_RATE, -6.0, false, Change::None);
        assert_same_mix_as_the_static_sound(TONE_RATE, -6.0, true, Change::None);
        assert_same_mix_as_the_static_sound(TONE_RATE, 0.0, true, Change::Volume(-12.0));
        assert_same_mix_as_the_static_sound(TONE_RATE, 0.0, true, Change::Stop);
        // At a rate that is not a whole multiple of the file rate, the last file frame gives a
        // tail of interpolated frames after it.
        assert_same_mix_as_the_static_sound(48_000, 0.0, false, Change::None);
    }

    #[test]
    fn at_two_times_the_file_rate_each_second_frame_is_a_file_frame() {
        let (mut manager, mut track) = manager(2 * TONE_RATE);
        track.play(pulled(0.0, false)).unwrap();
        let frames = manager.backend_mut().frames(2 * TONE_FRAMES);
        let even: Vec<_> = frames.iter().step_by(2).copied().collect();
        assert_eq!(even, pairs(&decoded(TONE)));
    }

    #[test]
    fn two_plays_of_one_file_have_their_own_positions() {
        let offset = 400;
        let (mut manager, mut track) = manager(TONE_RATE);
        track.play(pulled(0.0, true)).unwrap();
        let before = manager.backend_mut().frames(offset);
        track.play(pulled(0.0, true)).unwrap();
        let both = manager.backend_mut().frames(TONE_FRAMES);
        let file = pairs(&decoded(TONE));
        assert_eq!(before, file[..offset]);
        for (index, &frame) in both.iter().enumerate() {
            let first = file[(offset + index) % TONE_FRAMES];
            let second = file[index];
            assert_eq!(frame, (first.0 + second.0, first.1 + second.1), "{index}");
        }
    }

    #[test]
    fn a_pulled_ogg_is_stopped_when_the_mixer_drops_it() {
        let (mut manager, mut track) = manager(TONE_RATE);
        let handle = track.play(pulled(0.0, true)).unwrap();
        manager.backend_mut().frames(16);
        drop(track);
        drop(manager);
        assert_eq!(handle.state(), PlaybackState::Stopped);
    }

    #[test]
    fn a_file_that_ends_before_its_last_page_stops_with_the_error() {
        let bytes = include_bytes!("../tests/fixtures/tone-ends-early.ogg");
        let (mut manager, mut track) = manager(TONE_RATE);
        let mut handle = track
            .play(PulledOggData::new(
                Arc::from(&bytes[..]),
                Decibels(0.0),
                true,
            ))
            .unwrap();
        let frames = manager.backend_mut().frames(4000);
        assert_eq!(handle.state(), PlaybackState::Stopped);
        assert!(matches!(
            handle.pop_error(),
            Some(OggStreamError::EndedEarly)
        ));
        assert!(handle.pop_error().is_none());
        // The window reads two frames ahead, so the sound stops two frames before the error.
        let file = pairs(&frames_before_the_error(bytes));
        let played = file.len() - 2;
        assert_eq!(frames[..played], file[..played]);
        assert!(frames[played..].iter().all(|&frame| frame == (0.0, 0.0)));
    }

    fn frames_before_the_error(bytes: &[u8]) -> Vec<Frame> {
        let mut decoder = OggDecoder::new(Arc::from(bytes)).unwrap();
        let mut frames = Vec::new();
        while let Ok(packet) = decoder.next_frames() {
            frames.extend(packet);
        }
        frames
    }

    #[test]
    fn a_file_with_no_ogg_header_is_an_error_at_play() {
        let wav = crate::test_files::wav(0);
        let (_manager, mut track) = manager(TONE_RATE);
        let played = track.play(PulledOggData::new(Arc::from(wav), Decibels(0.0), false));
        assert!(matches!(
            played,
            Err(kira::PlaySoundError::IntoSoundError(_))
        ));
    }
}
