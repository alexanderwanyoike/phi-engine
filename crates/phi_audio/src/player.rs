use std::sync::Arc;

#[cfg(not(target_arch = "wasm32"))]
use kira::sound::streaming::StreamingSoundData;
use kira::track::TrackHandle;
use kira::Decibels;
#[cfg(not(target_arch = "wasm32"))]
use kira::PlaySoundError;

use crate::backend::PlaybackError;
#[cfg(not(target_arch = "wasm32"))]
use crate::ogg_decoder::OggDecoder;
#[cfg(target_arch = "wasm32")]
use crate::pulled_ogg::PulledOggData;
use crate::sound::SoundData;
use crate::sound_handle::SoundHandle;
use crate::volume_change::decibels;
use crate::Sound;

pub(crate) fn start(
    track: &mut TrackHandle,
    sound: &Sound,
    volume: f32,
    looped: bool,
) -> Result<SoundHandle, PlaybackError> {
    let volume = Decibels(decibels(volume));
    match sound.data() {
        SoundData::Static(data) => {
            let data = data.volume(volume);
            let data = if looped { data.loop_region(..) } else { data };
            Ok(SoundHandle::Static(track.play(data)?))
        }
        SoundData::Stream { bytes, .. } => stream(track, bytes, volume, looped),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn stream(
    track: &mut TrackHandle,
    bytes: &Arc<[u8]>,
    volume: Decibels,
    looped: bool,
) -> Result<SoundHandle, PlaybackError> {
    // kira starts the decoder thread before it checks the room of the track, and the thread of a
    // refused stream does not stop.
    if track.num_sounds() >= track.sound_capacity() {
        return Err(PlaybackError::Stream(PlaySoundError::SoundLimitReached));
    }
    let decoder = OggDecoder::new(Arc::clone(bytes)).map_err(PlaySoundError::IntoSoundError)?;
    let data = StreamingSoundData::from_decoder(decoder).volume(volume);
    let data = if looped { data.loop_region(..) } else { data };
    Ok(SoundHandle::Stream(track.play(data)?))
}

#[cfg(target_arch = "wasm32")]
fn stream(
    track: &mut TrackHandle,
    bytes: &Arc<[u8]>,
    volume: Decibels,
    looped: bool,
) -> Result<SoundHandle, PlaybackError> {
    let data = PulledOggData::new(Arc::clone(bytes), volume, looped);
    Ok(SoundHandle::Pulled(track.play(data)?))
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use kira::sound::PlaybackState;
    use kira::Tween;
    use phi_asset::{AssetPath, AssetServer, MemoryReader};
    use phi_core::App;

    use kira::track::TrackBuilder;
    use kira::AudioManager;

    use super::*;
    use crate::capture_backend::capture;
    use crate::capture_backend::CaptureBackend;
    use crate::test_files::{load, wav};
    use crate::AudioPlugin;

    fn sub_track(manager: &mut AudioManager<CaptureBackend>) -> TrackHandle {
        manager.add_sub_track(TrackBuilder::new()).unwrap()
    }

    #[test]
    fn the_player_loops_at_the_requested_volume_until_a_stop() {
        let sound = load("assets/sounds/tone.wav", wav(16384));
        let mut manager = capture(8000);
        let mut track = sub_track(&mut manager);
        let mut handle = start(&mut track, &sound, 0.5, true).unwrap();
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
        let mut track = sub_track(&mut manager);
        let handle = start(&mut track, &sound, 1.0, false).unwrap();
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
        let mut track = sub_track(&mut manager);
        let handle = start(&mut track, &sound, 1.0, true).unwrap();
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

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_full_track_refuses_a_stream_before_its_decoder_starts() {
        let one_shot = load("assets/sounds/tone.wav", wav(16384));
        let stream = Sound::ogg_stream(include_bytes!("../tests/fixtures/tone.ogg"));
        let mut manager = capture(22050);
        let mut track = manager
            .add_sub_track(TrackBuilder::new().sound_capacity(1))
            .unwrap();
        let _playing = start(&mut track, &one_shot, 1.0, true).unwrap();
        let refused = start(&mut track, &stream, 1.0, true).err();
        assert!(
            matches!(
                refused,
                Some(PlaybackError::Stream(PlaySoundError::SoundLimitReached))
            ),
            "{refused:?}"
        );
        let SoundData::Stream { bytes, .. } = stream.data() else {
            panic!("a long Ogg streams");
        };
        // The decoder holds a clone of the file bytes while its thread runs.
        assert_eq!(Arc::strong_count(bytes), 1);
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
        let mut track = sub_track(&mut manager);
        let _old_sound = start(&mut track, old.get(handle).unwrap(), 1.0, true).unwrap();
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
        let mut new_track = sub_track(&mut new_manager);
        let _new_sound = start(&mut new_track, new.get(handle).unwrap(), 1.0, true).unwrap();
        assert!(new_manager
            .backend_mut()
            .frames(32)
            .iter()
            .all(|&frame| frame == (0.5, 0.5)));
    }
}
