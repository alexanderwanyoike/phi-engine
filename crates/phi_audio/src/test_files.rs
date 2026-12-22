use std::io::Cursor;
use std::sync::Arc;
use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, Handle, MemoryReader};
use phi_core::{App, World};

use crate::{
    apply_audio_command, AudioCommand, AudioPlugin, FadeSeconds, PlaySoundArgs, Sound, SoundId,
    Volume,
};

pub(crate) fn wav(sample: i16) -> Vec<u8> {
    wav_samples(1, &[sample; 16])
}

pub(crate) fn wav_samples(channels: u16, samples: &[i16]) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(
        &mut bytes,
        hound::WavSpec {
            channels,
            sample_rate: 8000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )
    .unwrap();
    for &sample in samples {
        writer.write_sample(sample).unwrap();
    }
    writer.finalize().unwrap();
    bytes.into_inner()
}

pub(crate) fn load(path: &str, bytes: Vec<u8>) -> Arc<Sound> {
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

/// A play at full volume with no bus.
pub(crate) fn play(world: &mut World, id: SoundId, sound: Handle<Sound>, looped: bool) {
    let command = AudioCommand::Play(PlaySoundArgs {
        id,
        sound,
        bus: None,
        volume: Volume::FULL,
        looped,
        fade_in: FadeSeconds::ZERO,
    });
    apply_audio_command(world, command).unwrap();
}

pub(crate) fn stop(world: &mut World, id: SoundId) {
    let command = AudioCommand::Stop {
        id,
        fade: FadeSeconds::ZERO,
    };
    apply_audio_command(world, command).unwrap();
}

/// The `path` fields of the warnings that `run` logs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn warning_paths(run: impl FnOnce()) -> Vec<String> {
    use std::sync::{Arc, Mutex};

    use tracing::field::{Field, Visit};
    use tracing::{Event, Level, Subscriber};
    use tracing_subscriber::layer::{Context, Layer, SubscriberExt};

    struct Warnings(Arc<Mutex<Vec<String>>>);
    struct PathField(Option<String>);
    impl Visit for PathField {
        fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
            if field.name() == "path" {
                self.0 = Some(format!("{value:?}"));
            }
        }
    }
    impl<S: Subscriber> Layer<S> for Warnings {
        fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
            if event.metadata().level() == &Level::WARN {
                let mut path = PathField(None);
                event.record(&mut path);
                self.0.lock().unwrap().extend(path.0);
            }
        }
    }

    let warnings = Arc::new(Mutex::new(Vec::new()));
    let subscriber = tracing_subscriber::registry().with(Warnings(warnings.clone()));
    tracing::subscriber::with_default(subscriber, run);
    let paths = warnings.lock().unwrap().clone();
    paths
}
