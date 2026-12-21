#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;

#[cfg(not(target_arch = "wasm32"))]
use kira::sound::streaming::StreamingSoundData;
use kira::sound::SoundData as KiraSoundData;
use kira::track::{MainTrackHandle, TrackHandle};
use kira::{Decibels, PlaySoundError};

use crate::backend::PlaybackError;
#[cfg(not(target_arch = "wasm32"))]
use crate::ogg_decoder::OggDecoder;
use crate::sound::SoundData;
use crate::sound_handle::SoundHandle;
use crate::Sound;

/// The main track and a bus track both play sounds, and kira has no trait for that.
pub(crate) trait SoundTrack {
    fn play<D: KiraSoundData>(&mut self, data: D) -> Result<D::Handle, PlaySoundError<D::Error>>;
}

impl SoundTrack for MainTrackHandle {
    fn play<D: KiraSoundData>(&mut self, data: D) -> Result<D::Handle, PlaySoundError<D::Error>> {
        MainTrackHandle::play(self, data)
    }
}

impl SoundTrack for TrackHandle {
    fn play<D: KiraSoundData>(&mut self, data: D) -> Result<D::Handle, PlaySoundError<D::Error>> {
        TrackHandle::play(self, data)
    }
}

pub(crate) fn start(
    track: &mut impl SoundTrack,
    sound: &Sound,
    volume: f32,
    looped: bool,
) -> Result<SoundHandle, PlaybackError> {
    let volume = decibels(volume);
    match sound.data() {
        SoundData::Static(data) => {
            let data = data.volume(volume);
            let data = if looped { data.loop_region(..) } else { data };
            Ok(SoundHandle::Static(track.play(data)?))
        }
        #[cfg(not(target_arch = "wasm32"))]
        SoundData::Stream { bytes, .. } => {
            let decoder =
                OggDecoder::new(Arc::clone(bytes)).map_err(PlaySoundError::IntoSoundError)?;
            let data = StreamingSoundData::from_decoder(decoder).volume(volume);
            let data = if looped { data.loop_region(..) } else { data };
            Ok(SoundHandle::Stream(track.play(data)?))
        }
    }
}

/// kira takes decibels and plays -60 dB or less as silence.
fn decibels(volume: f32) -> Decibels {
    if volume <= 0.001 {
        Decibels::SILENCE
    } else {
        Decibels(20.0 * volume.log10())
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use kira::sound::PlaybackState;
    use kira::Tween;
    use phi_asset::{AssetPath, AssetServer, MemoryReader};
    use phi_core::App;

    use super::*;
    use crate::capture_backend::capture;
    use crate::test_files::{load, wav};
    use crate::AudioPlugin;

    #[test]
    fn the_player_loops_at_the_requested_volume_until_a_stop() {
        let sound = load("assets/sounds/tone.wav", wav(16384));
        let mut manager = capture(8000);
        let mut handle = start(manager.main_track(), &sound, 0.5, true).unwrap();
        let frames = manager.backend_mut().frames(64);
        // The volume goes through decibels, so it is 0.25 within a rounding error.
        assert!(
            frames
                .iter()
                .all(|&(left, right)| (left - 0.25).abs() < 1e-6 && left == right),
            "{frames:?}"
        );
        handle.stop(Tween::default());
        // The stop fades out over the 10 ms of the default tween, or 80 frames at 8 kHz.
        manager.backend_mut().frames(80);
        assert!(manager
            .backend_mut()
            .frames(64)
            .iter()
            .all(|&frame| frame == (0.0, 0.0)));
    }

    #[test]
    fn a_one_shot_ends_after_its_frames() {
        let sound = load("assets/sounds/tone.wav", wav(16384));
        let mut manager = capture(8000);
        let handle = start(manager.main_track(), &sound, 1.0, false).unwrap();
        let frames = manager.backend_mut().frames(32);
        assert!(
            frames[..16].iter().all(|&frame| frame == (0.5, 0.5)),
            "{frames:?}"
        );
        assert!(
            frames[16..].iter().all(|&frame| frame == (0.0, 0.0)),
            "{frames:?}"
        );
        manager.backend_mut().frames(1);
        assert_eq!(handle.state(), PlaybackState::Stopped);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn an_ogg_loop_plays_on_after_its_last_frame() {
        let sound = Sound::ogg_stream(include_bytes!("../tests/fixtures/tone.ogg"));
        let mut manager = capture(22050);
        let handle = start(manager.main_track(), &sound, 1.0, true).unwrap();
        // A streamed sound is silent while its decoder thread has no frames, so this counts the
        // frames with sound. One pass of the file has 1103 frames.
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut sounding = 0;
        while sounding <= 1103 {
            assert!(
                Instant::now() < deadline,
                "the Ogg loop stops after {sounding} frames"
            );
            let frames = manager.backend_mut().frames(64);
            sounding += frames.iter().filter(|frame| frame.0.abs() > 0.001).count();
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(handle.state(), PlaybackState::Playing);
    }

    #[test]
    fn a_playing_sound_keeps_its_frames_after_the_asset_reloads() {
        const PATH: &str = "assets/sounds/tone.wav";
        let reader = MemoryReader::default();
        reader.insert(PATH, wav(4096)).unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader.clone()))
            .add_plugin(AudioPlugin { headless: true });
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        let handle = server.load::<Sound>(PATH).unwrap();
        server.poll();

        let old = server.assets::<Sound>();
        let mut manager = capture(8000);
        let _old_sound = start(manager.main_track(), old.get(handle).unwrap(), 1.0, true).unwrap();
        assert!(manager
            .backend_mut()
            .frames(32)
            .iter()
            .all(|&frame| frame == (0.125, 0.125)));

        reader.insert(PATH, wav(16384)).unwrap();
        server.reload(AssetPath::new(PATH).unwrap().file());
        server.poll();
        let new = server.assets::<Sound>();
        assert_eq!(new.version(handle), Some(old.version(handle).unwrap() + 1));
        assert!(manager
            .backend_mut()
            .frames(32)
            .iter()
            .all(|&frame| frame == (0.125, 0.125)));

        let mut new_manager = capture(8000);
        let _new_sound = start(
            new_manager.main_track(),
            new.get(handle).unwrap(),
            1.0,
            true,
        )
        .unwrap();
        assert!(new_manager
            .backend_mut()
            .frames(32)
            .iter()
            .all(|&frame| frame == (0.5, 0.5)));
    }
}
