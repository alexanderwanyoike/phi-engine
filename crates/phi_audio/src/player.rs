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

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::time::Duration;

    use phi_asset::{AssetPath, AssetServer, MemoryReader};
    use phi_core::App;
    use rodio::{ChannelCount, SampleRate};

    use super::*;
    use crate::AudioPlugin;

    #[test]
    fn the_player_streams_and_loops_at_the_requested_volume() {
        let sound = load("assets/sounds/tone.wav", wav(16384));
        let (mixer, mut output) = rodio::mixer::mixer(
            ChannelCount::new(1).unwrap(),
            SampleRate::new(8000).unwrap(),
        );
        let player = start(&mixer, &sound, 0.5, true).unwrap();
        let samples: Vec<_> = output.by_ref().take(64).collect();
        assert_eq!(samples.len(), 64);
        assert!(
            samples.iter().all(|sample| (*sample - 0.25).abs() < 0.0001),
            "{samples:?}"
        );
        player.stop();
        // rodio applies control changes every 5 ms, or 40 samples at 8 kHz.
        assert!(output.skip(40).take(64).all(|sample| sample == 0.0));
    }
    #[test]
    fn an_ogg_repeats_without_buffering_the_whole_decode() {
        let sound = load(
            "assets/sounds/tone.ogg",
            include_bytes!("../tests/fixtures/tone.ogg").to_vec(),
        );
        let (mixer, mut output) = rodio::mixer::mixer(
            ChannelCount::new(1).unwrap(),
            SampleRate::new(22050).unwrap(),
        );
        let player = start(&mixer, &sound, 1.0, true).unwrap();
        let samples: Vec<_> = output.by_ref().take(4096).collect();
        assert_eq!(samples.len(), 4096);
        assert!(samples[..2048].iter().any(|sample| sample.abs() > 0.01));
        assert!(samples[2048..].iter().any(|sample| sample.abs() > 0.01));
        assert!(!player.empty());
    }

    fn wav(sample: i16) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        let mut writer = hound::WavWriter::new(
            &mut bytes,
            hound::WavSpec {
                channels: 1,
                sample_rate: 8000,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            },
        )
        .unwrap();
        for _ in 0..16 {
            writer.write_sample(sample).unwrap();
        }
        writer.finalize().unwrap();
        bytes.into_inner()
    }

    #[test]
    fn a_playing_sound_keeps_its_stream_after_the_asset_reloads() {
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
        let (mixer, mut output) = rodio::mixer::mixer(
            ChannelCount::new(1).unwrap(),
            SampleRate::new(8000).unwrap(),
        );
        let old_player = start(&mixer, old.get(handle).unwrap(), 1.0, true).unwrap();
        assert!(output
            .by_ref()
            .take(32)
            .all(|sample| (sample - 0.125).abs() < 0.0001));

        reader.insert(PATH, wav(16384)).unwrap();
        server.reload(AssetPath::new(PATH).unwrap().file());
        server.poll();
        let new = server.assets::<Sound>();
        assert_eq!(new.version(handle), Some(old.version(handle).unwrap() + 1));
        assert!(output
            .by_ref()
            .take(32)
            .all(|sample| (sample - 0.125).abs() < 0.0001));
        assert!(!old_player.empty());

        let (new_mixer, new_output) = rodio::mixer::mixer(
            ChannelCount::new(1).unwrap(),
            SampleRate::new(8000).unwrap(),
        );
        let new_player = start(&new_mixer, new.get(handle).unwrap(), 1.0, true).unwrap();
        assert!(new_output
            .take(32)
            .all(|sample| (sample - 0.5).abs() < 0.0001));
        assert!(!new_player.empty());
    }

    fn load(path: &str, bytes: Vec<u8>) -> std::sync::Arc<Sound> {
        let reader = MemoryReader::default();
        reader.insert(path, bytes).unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .add_plugin(AudioPlugin { headless: true });
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        let handle = server.load::<Sound>(path).unwrap();
        server
            .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
            .unwrap();
        server.assets::<Sound>().get(handle).unwrap().clone()
    }
}
