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
    use std::time::Duration;

    use phi_asset::{AssetPath, AssetServer, MemoryReader};
    use phi_core::App;
    use rodio::{ChannelCount, SampleRate};

    use super::*;
    use crate::AudioPlugin;

    #[test]
    fn the_player_streams_and_loops_at_the_requested_volume() {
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
            writer.write_sample(16384i16).unwrap();
        }
        writer.finalize().unwrap();
        let reader = MemoryReader::default();
        let path = "assets/sounds/tone.wav";
        reader.insert(path, bytes.into_inner()).unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .add_plugin(AudioPlugin { headless: true });
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        let sound = server.load::<Sound>(path).unwrap();
        server
            .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
            .unwrap();
        let assets = server.assets::<Sound>();
        let sound = assets.get(sound).unwrap();
        let (mixer, mut output) = rodio::mixer::mixer(
            ChannelCount::new(1).unwrap(),
            SampleRate::new(8000).unwrap(),
        );
        let player = start(&mixer, sound, 0.5, true).unwrap();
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
}
