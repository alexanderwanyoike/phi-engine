use std::time::Duration;

use phi_asset::{AssetError, AssetPath, AssetServer, Handle, LoadState, MemoryReader};
use phi_audio::{
    apply_audio_command, AudioCommand, AudioPlugin, FadeSeconds, PlaySoundArgs, Sound, SoundId,
    Volume,
};
use phi_core::App;

fn play(app: &mut App, id: SoundId, sound: Handle<Sound>, volume: f32, looped: bool) {
    let command = AudioCommand::Play(PlaySoundArgs {
        id,
        sound,
        bus: None,
        volume: Volume::new(volume).unwrap(),
        looped,
        fade_in: FadeSeconds::ZERO,
    });
    apply_audio_command(&mut app.world, command).unwrap();
}

fn stop(app: &mut App, id: SoundId) {
    let command = AudioCommand::Stop {
        id,
        fade: FadeSeconds::ZERO,
    };
    apply_audio_command(&mut app.world, command).unwrap();
}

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
fn sound_headers_select_the_format_and_the_loader_decodes_the_frames() {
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
    assert_eq!(sound.duration(), Duration::from_secs_f64(1.0 / 8000.0));
    let sound = assets.get(ogg_handle).unwrap();
    assert_eq!(sound.format(), SoundFormat::Ogg);
    assert_eq!(sound.duration(), Duration::from_secs_f64(1103.0 / 22050.0));
    let bad = AssetPath::new("assets/sounds/broken.ogg").unwrap();
    server.hold([bad.clone()]);
    assert!(server
        .wait_ready(std::slice::from_ref(&bad), Duration::from_secs(2))
        .is_err());
    assert!(
        matches!(server.state(&bad), Some(LoadState::Failed(AssetError::Parse { path, .. })) if path == "assets/sounds/broken.ogg")
    );
}

#[test]
fn headless_playback_keeps_loop_ids_and_path_stats_until_stop() {
    use phi_audio::{AudioOutput, AudioStats};

    let reader = MemoryReader::default();
    let path = "assets/sounds/tone.wav";
    reader.insert(path, wav()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AudioPlugin { headless: true });
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let sound = server.load::<Sound>(path).unwrap();
    server
        .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
        .unwrap();
    let once = SoundId::new(1);
    let repeating = SoundId::new(2);
    play(&mut app, once, sound, 0.5, false);
    play(&mut app, repeating, sound, 0.7, true);
    app.tick(0.016);
    let stats = app.world.get_resource::<AudioStats>().unwrap();
    assert!(!stats.hardware_available);
    assert_eq!(stats.total_played, 2);
    assert_eq!(stats.last_sound.as_deref(), Some(path));
    // The file has one frame at 8 kHz.
    assert_eq!(stats.last_sound_seconds, Some(1.0 / 8000.0));
    let output = app.world.get_resource::<AudioOutput>().unwrap();
    assert!(!output.is_playing(once));
    assert!(output.is_playing(repeating));

    app.tick(0.016);
    assert!(app
        .world
        .get_resource::<AudioOutput>()
        .unwrap()
        .is_playing(repeating));
    stop(&mut app, repeating);
    app.tick(0.016);
    assert!(!app
        .world
        .get_resource::<AudioOutput>()
        .unwrap()
        .is_playing(repeating));
    assert_eq!(
        app.world.get_resource::<AudioStats>().unwrap().total_played,
        2
    );
    let cancelled = SoundId::new(3);
    play(&mut app, cancelled, sound, 1.0, true);
    stop(&mut app, cancelled);
    app.tick(0.016);
    assert!(!app
        .world
        .get_resource::<AudioOutput>()
        .unwrap()
        .is_playing(cancelled));
    assert_eq!(
        app.world.get_resource::<AudioStats>().unwrap().total_played,
        2
    );
}

#[test]
fn invalid_volume_does_not_count_as_a_play() {
    use phi_audio::{AudioStats, PlaySound};

    let reader = MemoryReader::default();
    let path = "assets/sounds/tone.wav";
    reader.insert(path, wav()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AudioPlugin { headless: true });
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let sound = server.load::<Sound>(path).unwrap();
    server
        .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
        .unwrap();
    for volume in [-1.0, f32::NAN, f32::INFINITY] {
        app.world.send_event(PlaySound {
            id: SoundId::new(1),
            sound,
            volume,
            looped: true,
        });
    }
    app.tick(0.016);
    assert_eq!(
        app.world.get_resource::<AudioStats>().unwrap().total_played,
        0
    );
}

#[test]
fn a_wav_format_the_player_cannot_decode_fails_at_load() {
    let path = "assets/sounds/unsupported.wav";
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&42u32.to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&8000u32.to_le_bytes());
    bytes.extend_from_slice(&48000u32.to_le_bytes());
    bytes.extend_from_slice(&6u16.to_le_bytes());
    bytes.extend_from_slice(&48u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&6u32.to_le_bytes());
    bytes.extend_from_slice(&[0; 6]);
    let reader = MemoryReader::default();
    reader.insert(path, bytes).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AudioPlugin { headless: true });
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let asset_path = AssetPath::new(path).unwrap();
    server.hold([asset_path.clone()]);
    assert!(server
        .wait_ready(std::slice::from_ref(&asset_path), Duration::from_secs(2))
        .is_err());
    assert!(
        matches!(server.state(&asset_path), Some(LoadState::Failed(AssetError::Parse { path: failed, .. })) if failed == path)
    );
}

#[test]
fn a_sound_that_is_not_ready_plays_after_the_load_unless_stopped() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use phi_audio::{AudioOutput, AudioStats};
    use tracing::{Event, Level, Subscriber};
    use tracing_subscriber::layer::{Context, Layer, SubscriberExt};

    struct SoundWarnings(Arc<AtomicUsize>);
    impl<S: Subscriber> Layer<S> for SoundWarnings {
        fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
            let meta = event.metadata();
            if meta.level() == &Level::WARN && meta.target() == "phi_audio::playback_system" {
                self.0.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    let reader = MemoryReader::default();
    let path = "assets/sounds/tone.wav";
    reader.insert(path, wav()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AudioPlugin { headless: true });
    let sound = app
        .world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .load::<Sound>(path)
        .unwrap();
    let playing = SoundId::new(1);
    let cancelled = SoundId::new(2);
    let cancelled_early = SoundId::new(3);
    let warnings = Arc::new(AtomicUsize::new(0));
    let subscriber = tracing_subscriber::registry().with(SoundWarnings(warnings.clone()));
    tracing::subscriber::with_default(subscriber, || {
        for id in [playing, cancelled, cancelled_early] {
            play(&mut app, id, sound, 0.5, true);
        }
        app.tick(0.016);
        assert_eq!(
            app.world.get_resource::<AudioStats>().unwrap().total_played,
            0
        );
        stop(&mut app, cancelled_early);
        app.tick(0.016);
    });
    assert_eq!(warnings.load(Ordering::Relaxed), 1);
    app.world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
        .unwrap();
    stop(&mut app, cancelled);
    app.tick(0.016);

    let stats = app.world.get_resource::<AudioStats>().unwrap();
    assert_eq!(stats.total_played, 1);
    assert_eq!(stats.last_sound.as_deref(), Some(path));
    let output = app.world.get_resource::<AudioOutput>().unwrap();
    assert!(output.is_playing(playing));
    assert!(!output.is_playing(cancelled));
    assert!(!output.is_playing(cancelled_early));
}
