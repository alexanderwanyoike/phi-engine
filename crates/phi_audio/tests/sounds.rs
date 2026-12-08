use std::time::Duration;

use phi_asset::{AssetError, AssetPath, AssetServer, LoadState, MemoryReader};
use phi_audio::AudioPlugin;
use phi_core::App;

const BAD_WAV: &str = "assets/sounds/broken.wav";

#[test]
fn a_bad_wav_fails_at_load_with_its_path() {
    let reader = MemoryReader::default();
    reader.insert(BAD_WAV, vec![1, 2, 3]).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AudioPlugin { headless: true });
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let path = AssetPath::new(BAD_WAV).unwrap();
    server.hold([path.clone()]);
    assert!(server
        .wait_ready(std::slice::from_ref(&path), Duration::from_secs(2))
        .is_err());
    assert!(
        matches!(
            server.state(&path),
            Some(LoadState::Failed(AssetError::Parse { path, .. })) if path == BAD_WAV
        ),
        "{:?}",
        server.state(&path)
    );
}

fn wav() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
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
    writer.write_sample(123i16).unwrap();
    writer.finalize().unwrap();
    bytes.into_inner()
}

#[test]
fn sound_headers_select_the_format_and_keep_the_original_bytes() {
    use phi_audio::{Sound, SoundFormat};

    let reader = MemoryReader::default();
    let wav = wav();
    let ogg = include_bytes!("fixtures/tone.ogg");
    let wav_path = "assets/sounds/tone.WAV";
    let ogg_path = "assets/sounds/tone.ogg";
    reader.insert(wav_path, wav.clone()).unwrap();
    reader.insert(ogg_path, ogg.to_vec()).unwrap();
    reader
        .insert("assets/sounds/broken.ogg", wav.clone())
        .unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AudioPlugin { headless: true });
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let wav_handle = server.load::<Sound>(wav_path).unwrap();
    let ogg_handle = server.load::<Sound>(ogg_path).unwrap();
    let paths = [
        AssetPath::new(wav_path).unwrap(),
        AssetPath::new(ogg_path).unwrap(),
    ];
    server.wait_ready(&paths, Duration::from_secs(2)).unwrap();
    let assets = server.assets::<Sound>();
    let sound = assets.get(wav_handle).unwrap();
    assert_eq!(sound.format(), SoundFormat::Wav);
    assert_eq!(sound.bytes().as_ref(), wav);
    let sound = assets.get(ogg_handle).unwrap();
    assert_eq!(sound.format(), SoundFormat::Ogg);
    assert_eq!(sound.bytes().as_ref(), ogg);
    let bad = AssetPath::new("assets/sounds/broken.ogg").unwrap();
    server.hold([bad.clone()]);
    assert!(server
        .wait_ready(std::slice::from_ref(&bad), Duration::from_secs(2))
        .is_err());
    assert!(
        matches!(server.state(&bad), Some(LoadState::Failed(AssetError::Parse { path, .. })) if path == "assets/sounds/broken.ogg")
    );
}
