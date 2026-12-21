use std::io::Cursor;

use rodio::{decoder::DecoderError, mixer::Mixer, Decoder, Player};

use crate::{Sound, SoundFormat};

pub(crate) fn start(
    mixer: &Mixer,
    sound: &Sound,
    volume: f32,
    looped: bool,
) -> Result<Player, DecoderError> {
    let (player, source) = Player::new();
    player.set_volume(volume);
    let data = Cursor::new(sound.bytes().clone());
    if looped {
        // The decoder rewinds the file bytes instead of buffering decoded samples.
        player.append(Decoder::new_looped(data)?);
    } else {
        let decoder = match sound.format() {
            SoundFormat::Wav => Decoder::new_wav(data)?,
            SoundFormat::Ogg => Decoder::new_vorbis(data)?,
        };
        player.append(decoder);
    }
    mixer.add(source);
    Ok(player)
}

#[cfg(test)]
mod tests {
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
        let mut handle = start(&mut manager, &sound, 0.5, true).unwrap();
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
        let handle = start(&mut manager, &sound, 1.0, false).unwrap();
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

    #[test]
    fn an_ogg_loop_plays_on_after_its_last_frame() {
        let sound = load(
            "assets/sounds/tone.ogg",
            include_bytes!("../tests/fixtures/tone.ogg").to_vec(),
        );
        let mut manager = capture(22050);
        let handle = start(&mut manager, &sound, 1.0, true).unwrap();
        let frames = manager.backend_mut().frames(4096);
        assert!(frames[..1103].iter().any(|frame| frame.0.abs() > 0.01));
        assert!(frames[1103..].iter().any(|frame| frame.0.abs() > 0.01));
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
        let _old_sound = start(&mut manager, old.get(handle).unwrap(), 1.0, true).unwrap();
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
        let _new_sound = start(&mut new_manager, new.get(handle).unwrap(), 1.0, true).unwrap();
        assert!(new_manager
            .backend_mut()
            .frames(32)
            .iter()
            .all(|&frame| frame == (0.5, 0.5)));
    }
}
