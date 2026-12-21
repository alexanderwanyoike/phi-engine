use std::collections::BTreeMap;

use kira::backend::Backend;
use kira::sound::PlaybackState;
use kira::track::MainTrackBuilder;
use kira::{AudioManager, AudioManagerSettings, DefaultBackend, PlaySoundError, Tween};
use thiserror::Error;

#[cfg(not(target_arch = "wasm32"))]
use crate::ogg_decoder::OggStreamError;
use crate::sound_handle::SoundHandle;
use crate::{PlaySound, Sound, SoundId};

/// Tests give the output a kira backend that renders frames on request.
pub struct AudioOutput<B: Backend = DefaultBackend> {
    manager: Option<AudioManager<B>>,
    playing: BTreeMap<SoundId, Playing>,
    start: OutputStart,
}

enum OutputStart {
    WaitingForGesture { headless: bool },
    Started,
}

enum Playing {
    Device {
        handle: Box<SoundHandle>,
        path: String,
    },
    SilentLoop,
}

impl Playing {
    fn is_playing(&self) -> bool {
        match self {
            Self::Device { handle, .. } => handle.state() != PlaybackState::Stopped,
            Self::SilentLoop => true,
        }
    }

    // A kira sound plays on after its handle drops.
    fn stop(self) {
        if let Self::Device { mut handle, .. } = self {
            handle.stop(Tween::default());
        }
    }

    // kira stops a stream at a decode error and keeps the error in the handle.
    fn log_stream_error(&mut self) {
        if let Self::Device { handle, path } = self {
            if let Some(error) = handle.take_error() {
                tracing::warn!(%path, %error, "The sound stopped at a decode error");
            }
        }
    }
}

#[derive(Debug, Error)]
pub(crate) enum PlaybackError {
    #[error("sound volume must be finite and nonnegative, got {0}")]
    InvalidVolume(f32),
    #[error(transparent)]
    Play(#[from] PlaySoundError<()>),
    #[cfg(not(target_arch = "wasm32"))]
    #[error(transparent)]
    Stream(#[from] PlaySoundError<OggStreamError>),
}

impl Default for AudioOutput {
    fn default() -> Self {
        Self::try_open(true)
    }
}

impl AudioOutput {
    pub fn try_open(headless: bool) -> Self {
        if cfg!(target_arch = "wasm32") && !headless {
            Self::waiting_for_gesture(false)
        } else {
            Self {
                manager: if headless { None } else { open_manager() },
                playing: BTreeMap::new(),
                start: OutputStart::Started,
            }
        }
    }

    fn waiting_for_gesture(headless: bool) -> Self {
        Self {
            manager: None,
            playing: BTreeMap::new(),
            start: OutputStart::WaitingForGesture { headless },
        }
    }

    /// Starts the browser output on a user gesture. Returns whether a device is available.
    pub fn resume(&mut self) -> bool {
        if let OutputStart::WaitingForGesture { headless } = self.start {
            if !headless {
                self.manager = open_manager();
            }
            self.start = OutputStart::Started;
        }
        self.is_available()
    }
}

impl<B: Backend> AudioOutput<B> {
    pub(crate) fn is_started(&self) -> bool {
        matches!(self.start, OutputStart::Started)
    }

    pub fn is_available(&self) -> bool {
        self.manager.is_some()
    }

    pub fn is_playing(&self, id: SoundId) -> bool {
        self.playing.get(&id).is_some_and(Playing::is_playing)
    }

    pub(crate) fn play_file(
        &mut self,
        event: PlaySound,
        sound: &Sound,
        path: &str,
    ) -> Result<(), PlaybackError> {
        if !event.volume.is_finite() || event.volume < 0.0 {
            return Err(PlaybackError::InvalidVolume(event.volume));
        }

        self.stop(event.id);
        if let Some(manager) = &mut self.manager {
            let handle = crate::player::start(manager, sound, event.volume, event.looped)?;
            self.playing.insert(
                event.id,
                Playing::Device {
                    handle: Box::new(handle),
                    path: path.to_owned(),
                },
            );
        } else if event.looped {
            self.playing.insert(event.id, Playing::SilentLoop);
        }
        Ok(())
    }

    pub(crate) fn stop(&mut self, id: SoundId) {
        if let Some(mut playing) = self.playing.remove(&id) {
            playing.log_stream_error();
            playing.stop();
        }
    }

    pub(crate) fn prune_finished(&mut self) {
        self.playing.retain(|_, player| {
            let playing = player.is_playing();
            if !playing {
                player.log_stream_error();
            }
            playing
        });
    }
}

/// kira gives a track room for 128 sounds by default, and a busy game (many bullets or footsteps)
/// plays more at the same time.
const SOUND_CAPACITY: usize = 1024;

pub(crate) fn manager_settings<B: Backend>(backend_settings: B::Settings) -> AudioManagerSettings<B>
where
    B::Settings: Default,
{
    AudioManagerSettings {
        main_track_builder: MainTrackBuilder::new().sound_capacity(SOUND_CAPACITY),
        backend_settings,
        ..AudioManagerSettings::default()
    }
}

fn open_manager() -> Option<AudioManager<DefaultBackend>> {
    // kira opens and starts the cpal stream in this call.
    match AudioManager::new(manager_settings(Default::default())) {
        Ok(manager) => {
            tracing::info!("Audio output initialized (kira/cpal)");
            Some(manager)
        }
        Err(error) => {
            tracing::debug!(%error, "No audio output device available; running headless audio");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use phi_asset::{AssetPath, AssetServer, MemoryReader};
    use phi_core::App;

    use super::*;
    use crate::capture_backend::{capture, CaptureBackend};
    use crate::test_files::{load, wav};
    use crate::{is_sound_active, AudioPlugin, AudioStats, StopSound};

    #[test]
    fn before_the_gesture_one_shots_are_dropped_and_loops_wait() {
        let path = "assets/sounds/jump.wav";
        let reader = MemoryReader::default();
        reader
            .insert(
                path,
                include_bytes!("../../../templates/3d/assets/sounds/jump.wav").to_vec(),
            )
            .unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .add_plugin(AudioPlugin { headless: true });
        app.insert_resource(AudioOutput::waiting_for_gesture(true));
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        let sound = server.load::<Sound>(path).unwrap();
        server
            .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
            .unwrap();

        let once = SoundId::new(1);
        let repeated = SoundId::new(2);
        let cancelled = SoundId::new(3);
        for (id, looped) in [(once, false), (repeated, true), (cancelled, true)] {
            app.world.send_event(PlaySound {
                id,
                sound,
                volume: 1.0,
                looped,
            });
        }
        app.tick(0.016);
        assert_eq!(
            app.world.get_resource::<AudioStats>().unwrap().total_played,
            0
        );
        assert!(!is_sound_active(&app.world, once));
        assert!(is_sound_active(&app.world, repeated));
        assert!(!app
            .world
            .get_resource::<AudioOutput>()
            .unwrap()
            .is_playing(repeated));

        app.world.send_event(StopSound { id: cancelled });
        app.tick(0.016);
        app.world
            .get_resource_mut::<AudioOutput>()
            .unwrap()
            .resume();
        app.tick(0.016);
        assert_eq!(
            app.world.get_resource::<AudioStats>().unwrap().total_played,
            1
        );
        let output = app.world.get_resource::<AudioOutput>().unwrap();
        assert!(output.is_playing(repeated));
        assert!(!output.is_playing(once));
        assert!(!output.is_playing(cancelled));
    }

    #[test]
    fn two_hundred_one_shots_at_once_all_start() {
        let path = "assets/sounds/tone.wav";
        let sound = load(path, wav(16384));
        let mut output = AudioOutput::<CaptureBackend> {
            manager: Some(capture(8000)),
            playing: BTreeMap::new(),
            start: OutputStart::Started,
        };
        let handle = AssetServer::new(MemoryReader::default())
            .load::<Sound>(path)
            .unwrap();
        for id in 1..=200 {
            output
                .play_file(
                    PlaySound {
                        id: SoundId::new(id),
                        sound: handle,
                        volume: 1.0,
                        looped: false,
                    },
                    &sound,
                    path,
                )
                .unwrap_or_else(|error| panic!("one-shot {id}: {error}"));
        }
        assert!((1..=200).all(|id| output.is_playing(SoundId::new(id))));
    }

    /// The `path` fields of the warnings that `run` logs.
    #[cfg(not(target_arch = "wasm32"))]
    fn warning_paths(run: impl FnOnce()) -> Vec<String> {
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

    /// A stream of an Ogg that ends before the length of its last page, after kira stops it at
    /// the decode error.
    #[cfg(not(target_arch = "wasm32"))]
    fn stream_stopped_at_a_decode_error(path: &str) -> (AudioOutput<CaptureBackend>, SoundId) {
        use std::time::Instant;

        let sound = load(
            path,
            include_bytes!("../tests/fixtures/tone-ends-early.ogg").to_vec(),
        );
        let handle = AssetServer::new(MemoryReader::default())
            .load::<Sound>(path)
            .unwrap();
        let mut output = AudioOutput::<CaptureBackend> {
            manager: Some(capture(22050)),
            playing: BTreeMap::new(),
            start: OutputStart::Started,
        };
        let id = SoundId::new(1);
        let event = PlaySound {
            id,
            sound: handle,
            volume: 1.0,
            looped: false,
        };
        output.play_file(event, &sound, path).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while output.is_playing(id) {
            assert!(Instant::now() < deadline, "the stream does not stop");
            output.manager.as_mut().unwrap().backend_mut().frames(64);
            std::thread::sleep(Duration::from_millis(1));
        }
        (output, id)
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_stream_that_stops_at_a_decode_error_logs_its_path() {
        let path = "assets/music/ends-early.ogg";
        let (mut output, _) = stream_stopped_at_a_decode_error(path);
        assert_eq!(warning_paths(|| output.prune_finished()), [path]);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_stop_of_a_stream_that_stopped_at_a_decode_error_logs_its_path() {
        let path = "assets/music/ends-early.ogg";
        let (mut output, id) = stream_stopped_at_a_decode_error(path);
        assert_eq!(warning_paths(|| output.stop(id)), [path]);
    }

    #[test]
    fn a_stop_and_a_new_play_with_the_same_id_end_the_old_sound() {
        let path = "assets/sounds/tone.wav";
        let reader = MemoryReader::default();
        reader.insert(path, wav(16384)).unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .add_plugin(AudioPlugin { headless: true });
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        let handle = server.load::<Sound>(path).unwrap();
        server
            .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
            .unwrap();
        let sound = server.assets::<Sound>().get(handle).unwrap().clone();
        let mut output = AudioOutput::<CaptureBackend> {
            manager: Some(capture(8000)),
            playing: BTreeMap::new(),
            start: OutputStart::Started,
        };
        let id = SoundId::new(1);
        let play = |volume| PlaySound {
            id,
            sound: handle,
            volume,
            looped: true,
        };
        let frames = |output: &mut AudioOutput<CaptureBackend>, count| {
            output.manager.as_mut().unwrap().backend_mut().frames(count)
        };

        output.play_file(play(1.0), &sound, path).unwrap();
        assert!(frames(&mut output, 16).iter().all(|frame| frame.0 > 0.49));
        output.play_file(play(0.5), &sound, path).unwrap();
        // The old sound fades out over the 80 frames of the 10 ms stop tween.
        frames(&mut output, 80);
        assert!(frames(&mut output, 16)
            .iter()
            .all(|frame| (frame.0 - 0.25).abs() < 1e-6));

        output.stop(id);
        frames(&mut output, 80);
        assert!(frames(&mut output, 16)
            .iter()
            .all(|&frame| frame == (0.0, 0.0)));
        assert!(!output.is_playing(id));
    }
}
