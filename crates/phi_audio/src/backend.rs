use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use kira::backend::Backend;
use kira::sound::PlaybackState;
use kira::track::{TrackBuilder, TrackHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, PlaySoundError, Tween};
use phi_asset::{AssetServer, Handle};
use thiserror::Error;

use crate::ogg_decoder::OggStreamError;
use crate::sound_event::{EndReason, SoundEvent};
use crate::sound_handle::SoundHandle;
use crate::volume_change::{decibels, SentVolumes, Target, VolumeChange};
use crate::{AudioMixer, BusName, Sound, SoundId};

/// Tests give the output a kira backend that renders frames on request.
pub struct AudioOutput<B: Backend = DefaultBackend> {
    manager: Option<AudioManager<B>>,
    /// Made at the first sync after the manager starts.
    tracks: Option<Tracks>,
    playing: BTreeMap<SoundId, Playing>,
    sent: SentVolumes,
    /// The paths that have a warning for a kira error.
    warned: BTreeSet<String>,
    start: OutputStart,
}

/// What one sync sent to kira. With no device, each play counts.
#[derive(Debug, Default)]
pub(crate) struct Synced {
    pub(crate) played: Vec<Handle<Sound>>,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "only the tests read the changes of a frame")
    )]
    pub(crate) changes: Vec<VolumeChange>,
}

/// The master track is a sub-track of the kira main track. kira makes each track at its builder
/// volume with no ramp, but the main track is made when the manager opens, and the output has no
/// mixer volume then. A later `set_volume` would move it across a render block, so a waiting
/// loop would start too loud for a moment. `open_tracks` makes the master track from the mixer.
struct Tracks {
    master: TrackHandle,
    buses: BTreeMap<BusName, TrackHandle>,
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
    #[error("the bus has no kira track")]
    NoTrack,
    #[error(transparent)]
    Play(#[from] PlaySoundError<()>),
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
            let manager = if headless { None } else { open_manager() };
            Self::new(manager, OutputStart::Started)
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
    fn new(manager: Option<AudioManager<B>>, start: OutputStart) -> Self {
        Self {
            manager,
            tracks: None,
            playing: BTreeMap::new(),
            sent: SentVolumes::default(),
            warned: BTreeSet::new(),
            start,
        }
    }

    fn waiting_for_gesture(headless: bool) -> Self {
        Self::new(None, OutputStart::WaitingForGesture { headless })
    }

    #[cfg(test)]
    fn started(manager: AudioManager<B>) -> Self {
        Self::new(Some(manager), OutputStart::Started)
    }

    /// False while the browser waits for the first press.
    pub fn is_started(&self) -> bool {
        matches!(self.start, OutputStart::Started)
    }

    pub fn is_available(&self) -> bool {
        self.manager.is_some()
    }

    pub fn is_playing(&self, id: SoundId) -> bool {
        self.playing.get(&id).is_some_and(Playing::is_playing)
    }

    /// Plays the sounds that start, stops the sounds that stop, and sends kira the volumes that
    /// changed with a tween of one frame.
    pub(crate) fn sync_output(
        &mut self,
        events: &[SoundEvent],
        mixer: &AudioMixer,
        server: &AssetServer,
        delta: f32,
    ) -> Synced {
        self.prune_finished();
        self.open_tracks(mixer);
        let mut played = Vec::new();
        for event in events {
            match event {
                SoundEvent::Started {
                    id,
                    sound,
                    bus,
                    volume,
                    looped,
                } => {
                    if self.start_sound(*id, *sound, bus.as_ref(), *volume, *looped, server) {
                        played.push(*sound);
                    }
                }
                SoundEvent::Ended {
                    id,
                    reason: EndReason::Stopped,
                    ..
                } => self.stop(*id),
                SoundEvent::Ended { id, .. } => {
                    if let Some(mut playing) = self.playing.remove(id) {
                        playing.log_stream_error();
                    }
                }
            }
        }
        let changes = self.send_changes(mixer, delta);
        Synced { played, changes }
    }

    /// Makes the master and bus tracks at their current volumes, so that no sound ramps from
    /// the kira default of 0 dB.
    fn open_tracks(&mut self, mixer: &AudioMixer) {
        let Some(manager) = &mut self.manager else {
            return;
        };
        if self.tracks.is_some() {
            return;
        }
        let targets: Vec<_> = mixer.output_targets().collect();
        let track = |volume: f32| {
            TrackBuilder::new()
                .volume(Decibels(decibels(volume)))
                .sound_capacity(SOUND_CAPACITY)
        };
        let buses: Vec<_> = targets
            .iter()
            .filter_map(|(target, volume)| match target {
                Target::Bus(name) => Some((name.clone(), *volume)),
                _ => None,
            })
            .collect();
        let master = track(mixer.volume()).sub_track_capacity(buses.len());
        let mut master = match manager.add_sub_track(master) {
            Ok(master) => master,
            Err(error) => {
                tracing::warn!(%error, "Cannot make the master track. Audio plays with no device.");
                self.manager = None;
                return;
            }
        };
        let buses = buses
            .into_iter()
            .filter_map(|(name, volume)| match master.add_sub_track(track(volume)) {
                Ok(track) => Some((name, track)),
                Err(error) => {
                    tracing::warn!(bus = name.as_str(), %error, "Cannot make the track of the bus");
                    None
                }
            })
            .collect();
        self.sent.changes(targets);
        self.tracks = Some(Tracks { master, buses });
    }

    fn start_sound(
        &mut self,
        id: SoundId,
        handle: Handle<Sound>,
        bus: Option<&BusName>,
        volume: f32,
        looped: bool,
        server: &AssetServer,
    ) -> bool {
        let (Some(path), Some(sound)) = (server.path(handle), server.get(handle)) else {
            return false;
        };
        self.sent.insert(Target::Sound(id), volume);
        self.play(id, &sound, &path.to_string(), bus, volume, looped)
    }

    fn play(
        &mut self,
        id: SoundId,
        sound: &Sound,
        path: &str,
        bus: Option<&BusName>,
        volume: f32,
        looped: bool,
    ) -> bool {
        if self.manager.is_none() {
            if looped {
                self.playing.insert(id, Playing::SilentLoop);
            }
            return true;
        }
        let Some(tracks) = &mut self.tracks else {
            return false;
        };
        // A bus with no track is refused, so that its volume and mute are never skipped.
        let track = match bus {
            Some(name) => tracks.buses.get_mut(name),
            None => Some(&mut tracks.master),
        };
        let started = match track {
            Some(track) => crate::player::start(track, sound, volume, looped),
            None => Err(PlaybackError::NoTrack),
        };
        match started {
            Ok(handle) => {
                let handle = Box::new(handle);
                let path = path.to_owned();
                self.playing.insert(id, Playing::Device { handle, path });
                true
            }
            Err(error) => {
                if self.warned.insert(path.to_owned()) {
                    let bus = bus.map_or("", BusName::as_str);
                    tracing::warn!(%path, bus, %error, "Cannot play sound");
                }
                false
            }
        }
    }

    /// Also with no device, so that `sent` forgets the sounds that end.
    fn send_changes(&mut self, mixer: &AudioMixer, delta: f32) -> Vec<VolumeChange> {
        let changes = self.sent.changes(mixer.output_targets());
        let Some(tracks) = &mut self.tracks else {
            return changes;
        };
        let tween = Tween {
            duration: Duration::from_secs_f32(delta),
            ..Tween::default()
        };
        for change in &changes {
            let volume = Decibels(change.decibels);
            match &change.target {
                Target::Master => tracks.master.set_volume(volume, tween),
                Target::Bus(name) => {
                    if let Some(track) = tracks.buses.get_mut(name) {
                        track.set_volume(volume, tween);
                    }
                }
                Target::Sound(id) => {
                    if let Some(Playing::Device { handle, .. }) = self.playing.get_mut(id) {
                        handle.set_volume(volume, tween);
                    }
                }
            }
        }
        changes
    }

    /// The file frames that each pulled Ogg passed, over all passes of a loop.
    #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
    pub fn pulled_frames(&self) -> Vec<u64> {
        self.playing
            .values()
            .filter_map(|playing| match playing {
                Playing::Device { handle, .. } => handle.pulled_frames(),
                Playing::SilentLoop => None,
            })
            .collect()
    }

    fn stop(&mut self, id: SoundId) {
        if let Some(mut playing) = self.playing.remove(&id) {
            playing.log_stream_error();
            playing.stop();
        }
    }

    fn prune_finished(&mut self) {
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
    #[cfg(not(target_arch = "wasm32"))]
    use crate::test_files::warning_paths;
    use crate::test_files::{load, wav, wav_samples};
    use crate::test_files::{play, stop};
    use crate::{is_sound_active, AudioPlugin, AudioStats};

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
        app.insert_resource(AudioOutput::<DefaultBackend>::waiting_for_gesture(true));
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        let sound = server.load::<Sound>(path).unwrap();
        server
            .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
            .unwrap();

        let once = SoundId::new(1);
        let repeated = SoundId::new(2);
        let cancelled = SoundId::new(3);
        for (id, looped) in [(once, false), (repeated, true), (cancelled, true)] {
            play(&mut app.world, id, sound, looped);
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

        stop(&mut app.world, cancelled);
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
        let mut output = AudioOutput::started(capture(8000));
        output.open_tracks(&music_mixer(1.0));
        for id in 1..=200 {
            output.play(SoundId::new(id), &sound, path, None, 1.0, false);
        }
        assert!((1..=200).all(|id| output.is_playing(SoundId::new(id))));
    }

    const FRAME: f32 = 1.0 / 60.0;

    /// A server with the sound at `path` loaded.
    fn sound_server(path: &str, bytes: Vec<u8>) -> (AssetServer, phi_asset::Handle<Sound>) {
        let reader = MemoryReader::default();
        reader.insert(path, bytes).unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(crate::sound::SoundLoader);
        let handle = server.load::<Sound>(path).unwrap();
        server
            .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
            .unwrap();
        (server, handle)
    }

    fn music_mixer(volume: f32) -> crate::AudioMixer {
        let settings: crate::AudioSettings =
            toml::from_str(&format!("[buses]\nmusic = {{ volume = {volume} }}")).unwrap();
        crate::AudioMixer::new(&settings)
    }

    fn music() -> Option<crate::BusName> {
        Some(crate::BusName::new("music").unwrap())
    }

    fn full() -> crate::Volume {
        crate::Volume::FULL
    }

    /// One frame of the mixer and of the output, with the file at the given length.
    fn frame(
        output: &mut AudioOutput<CaptureBackend>,
        mixer: &mut crate::AudioMixer,
        server: &AssetServer,
        seconds: f64,
    ) -> Synced {
        let started = output.is_started();
        mixer.update(FRAME, started, |_| crate::sound_file::SoundFile::Ready {
            seconds,
        });
        let events = mixer.take_events();
        output.sync_output(&events, mixer, server, FRAME)
    }

    fn render(output: &mut AudioOutput<CaptureBackend>, count: usize) -> Vec<(f32, f32)> {
        output.manager.as_mut().unwrap().backend_mut().frames(count)
    }

    fn all_near(frames: &[(f32, f32)], value: f32) -> bool {
        frames
            .iter()
            .all(|&(left, right)| (left - value).abs() < 1e-4 && left == right)
    }

    #[test]
    fn a_sound_plays_on_the_track_of_its_bus_and_follows_the_bus_volume() {
        let path = "assets/sounds/tone.wav";
        let (server, sound) = sound_server(path, wav(16384));
        let mut mixer = music_mixer(0.5);
        let mut output = AudioOutput::started(capture(8000));
        let id = SoundId::new(1);
        mixer.play(id, sound, music(), full(), true, crate::FadeSeconds::ZERO);
        frame(&mut output, &mut mixer, &server, 1.0);
        let frames = render(&mut output, 16);
        assert!(all_near(&frames, 0.25), "{frames:?}");

        mixer.set_bus_volume(
            &music().unwrap(),
            crate::Volume::new(1.0).unwrap(),
            crate::FadeSeconds::ZERO,
        );
        frame(&mut output, &mut mixer, &server, 1.0);
        // The change goes to kira with a tween of one frame, 134 frames at 8 kHz.
        render(&mut output, 140);
        let frames = render(&mut output, 16);
        assert!(all_near(&frames, 0.5), "{frames:?}");
    }

    #[test]
    fn a_game_with_no_buses_plays_on_the_master_track() {
        let path = "assets/sounds/tone.wav";
        let (server, sound) = sound_server(path, wav(16384));
        let mut mixer = crate::AudioMixer::new(&crate::AudioSettings::default());
        mixer.set_volume(crate::Volume::new(0.5).unwrap());
        let mut output = AudioOutput::started(capture(8000));
        mixer.play(
            SoundId::new(1),
            sound,
            None,
            full(),
            true,
            crate::FadeSeconds::ZERO,
        );
        frame(&mut output, &mut mixer, &server, 1.0);
        let frames = render(&mut output, 16);
        assert!(all_near(&frames, 0.25), "{frames:?}");
    }

    #[test]
    fn the_master_volume_applies_from_the_first_frame() {
        let path = "assets/sounds/tone.wav";
        let (server, sound) = sound_server(path, wav(16384));
        let mut mixer = music_mixer(1.0);
        mixer.set_volume(crate::Volume::new(0.5).unwrap());
        let mut output = AudioOutput::started(capture(8000));
        mixer.play(
            SoundId::new(1),
            sound,
            None,
            full(),
            true,
            crate::FadeSeconds::ZERO,
        );
        frame(&mut output, &mut mixer, &server, 1.0);
        let frames = render(&mut output, 16);
        assert!(all_near(&frames, 0.25), "{frames:?}");
    }

    #[test]
    fn the_end_of_a_one_shot_on_the_frame_clock_does_not_cut_its_sound() {
        let path = "assets/sounds/long.wav";
        let (server, sound) = sound_server(path, wav_samples(1, &[16384; 8000]));
        let mut mixer = music_mixer(1.0);
        let mut output = AudioOutput::started(capture(8000));
        let id = SoundId::new(1);
        mixer.play(id, sound, None, full(), false, crate::FadeSeconds::ZERO);
        // The mixer gets a short length, so it ends the one-shot before kira does.
        frame(&mut output, &mut mixer, &server, 0.02);
        frame(&mut output, &mut mixer, &server, 0.02);
        assert!(!mixer.is_active(id));
        render(&mut output, 100);
        let frames = render(&mut output, 16);
        assert!(all_near(&frames, 0.5), "{frames:?}");
    }

    #[test]
    fn a_one_shot_shorter_than_a_frame_plays() {
        let path = "assets/sounds/tone.wav";
        let (server, sound) = sound_server(path, wav(16384));
        let mut mixer = music_mixer(1.0);
        let mut output = AudioOutput::started(capture(8000));
        let id = SoundId::new(1);
        mixer.play(id, sound, None, full(), false, crate::FadeSeconds::ZERO);
        // The file has 16 frames at 8 kHz, so the mixer starts and ends it in one frame.
        frame(&mut output, &mut mixer, &server, 0.002);
        assert!(!mixer.is_active(id));
        let frames = render(&mut output, 16);
        assert!(all_near(&frames, 0.5), "{frames:?}");
    }

    #[test]
    fn a_sound_gets_no_volume_change_in_the_frame_of_its_start() {
        let path = "assets/sounds/tone.wav";
        let (server, sound) = sound_server(path, wav(16384));
        let mut mixer = music_mixer(0.5);
        let mut output = AudioOutput::started(capture(8000));
        frame(&mut output, &mut mixer, &server, 1.0);
        let volume = crate::Volume::new(0.8).unwrap();
        mixer.play(
            SoundId::new(1),
            sound,
            music(),
            volume,
            true,
            crate::FadeSeconds::ZERO,
        );
        let synced = frame(&mut output, &mut mixer, &server, 1.0);
        assert_eq!(synced.played, [sound]);
        assert_eq!(synced.changes, []);
    }

    #[test]
    fn the_first_sync_after_the_press_sends_no_change() {
        let path = "assets/sounds/tone.wav";
        let (server, sound) = sound_server(path, wav(16384));
        let mut mixer = music_mixer(0.5);
        mixer.set_volume(crate::Volume::new(0.5).unwrap());
        let mut output = AudioOutput::<CaptureBackend>::waiting_for_gesture(false);
        mixer.play(
            SoundId::new(1),
            sound,
            music(),
            full(),
            true,
            crate::FadeSeconds::ZERO,
        );
        frame(&mut output, &mut mixer, &server, 1.0);

        output.manager = Some(capture(8000));
        output.start = OutputStart::Started;
        let synced = frame(&mut output, &mut mixer, &server, 1.0);
        assert_eq!(synced.played, [sound]);
        assert_eq!(synced.changes, []);
    }

    #[test]
    fn with_no_device_the_output_gives_the_volume_changes_and_forgets_ended_sounds() {
        let path = "assets/sounds/tone.wav";
        let (server, sound) = sound_server(path, wav(16384));
        let mut mixer = music_mixer(1.0);
        let mut output = AudioOutput::<CaptureBackend>::new(None, OutputStart::Started);
        frame(&mut output, &mut mixer, &server, 1.0);
        let id = SoundId::new(1);
        mixer.play(id, sound, music(), full(), false, crate::FadeSeconds::ZERO);
        frame(&mut output, &mut mixer, &server, 1.0);
        mixer.stop(id, crate::FadeSeconds::ZERO);
        mixer.set_bus_volume(
            &music().unwrap(),
            crate::Volume::new(0.5).unwrap(),
            crate::FadeSeconds::ZERO,
        );

        let synced = frame(&mut output, &mut mixer, &server, 1.0);
        assert_eq!(synced.changes.len(), 1, "{:?}", synced.changes);
        assert_eq!(synced.changes[0].target, Target::Bus(music().unwrap()));
        assert!(!output.sent.contains(&Target::Sound(id)));
    }

    #[test]
    fn a_stop_in_the_mixer_stops_the_sound() {
        let path = "assets/sounds/tone.wav";
        let (server, sound) = sound_server(path, wav(16384));
        let mut mixer = music_mixer(1.0);
        let mut output = AudioOutput::started(capture(8000));
        let id = SoundId::new(1);
        mixer.play(id, sound, None, full(), true, crate::FadeSeconds::ZERO);
        frame(&mut output, &mut mixer, &server, 1.0);
        mixer.stop(id, crate::FadeSeconds::ZERO);
        frame(&mut output, &mut mixer, &server, 1.0);
        // The stop fades out over the 80 frames of the 10 ms kira tween.
        render(&mut output, 80);
        let frames = render(&mut output, 16);
        assert!(all_near(&frames, 0.0), "{frames:?}");
        assert!(!output.is_playing(id));
    }

    #[test]
    fn the_start_of_the_output_uses_the_current_volumes_and_plays_the_waiting_loops() {
        let path = "assets/sounds/tone.wav";
        let (server, sound) = sound_server(path, wav(16384));
        let mut mixer = music_mixer(1.0);
        let mut output = AudioOutput::<CaptureBackend>::waiting_for_gesture(false);
        let id = SoundId::new(1);
        mixer.play(id, sound, music(), full(), true, crate::FadeSeconds::ZERO);
        mixer.set_bus_volume(
            &music().unwrap(),
            crate::Volume::new(0.5).unwrap(),
            crate::FadeSeconds::ZERO,
        );
        frame(&mut output, &mut mixer, &server, 1.0);
        assert_eq!(mixer.sound_state(id), Some(crate::SoundState::Waiting));

        output.manager = Some(capture(8000));
        output.start = OutputStart::Started;
        frame(&mut output, &mut mixer, &server, 1.0);
        // kira makes the bus track at the bus volume, so the first frames have no ramp.
        let frames = render(&mut output, 16);
        assert!(all_near(&frames, 0.25), "{frames:?}");
    }

    /// A stream of an Ogg that ends before the length of its last page, after kira stops it at
    /// the decode error.
    #[cfg(not(target_arch = "wasm32"))]
    fn stream_stopped_at_a_decode_error(path: &str) -> (AudioOutput<CaptureBackend>, SoundId) {
        use std::time::Instant;

        let sound = Sound::ogg_stream(include_bytes!("../tests/fixtures/tone-ends-early.ogg"));
        let mut output = AudioOutput::started(capture(22050));
        output.open_tracks(&music_mixer(1.0));
        let id = SoundId::new(1);
        output.play(id, &sound, path, None, 1.0, false);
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
    fn a_kira_error_logs_one_warning_for_each_path_and_the_mixer_keeps_the_sound() {
        let path = "assets/sounds/tone.wav";
        let (server, sound) = sound_server(path, wav(16384));
        let mut mixer = music_mixer(1.0);
        let mut output = AudioOutput::started(capture(8000));
        let count = SOUND_CAPACITY as u64 + 2;
        for id in 1..=count {
            mixer.play(
                SoundId::new(id),
                sound,
                None,
                full(),
                true,
                crate::FadeSeconds::ZERO,
            );
        }
        let mut synced = None;
        let warnings =
            warning_paths(|| synced = Some(frame(&mut output, &mut mixer, &server, 1.0)));
        assert_eq!(warnings, [path]);
        assert!(mixer.is_active(SoundId::new(count)));
        // A play that kira refuses does not count in AudioStats.
        assert_eq!(synced.unwrap().played.len(), SOUND_CAPACITY);
    }

    #[test]
    fn an_output_with_no_room_for_the_master_track_runs_as_no_device() {
        let path = "assets/sounds/tone.wav";
        let (server, sound) = sound_server(path, wav(16384));
        let mut manager = capture(8000);
        let taken: Vec<_> = std::iter::repeat_with(|| manager.add_sub_track(TrackBuilder::new()))
            .take_while(Result::is_ok)
            .collect();
        assert!(!taken.is_empty());
        let mut mixer = music_mixer(1.0);
        let mut output = AudioOutput::started(manager);
        let id = SoundId::new(1);
        mixer.play(id, sound, music(), full(), true, crate::FadeSeconds::ZERO);
        let synced = frame(&mut output, &mut mixer, &server, 1.0);
        assert!(!output.is_available());
        assert_eq!(synced.played, [sound]);
        assert!(output.is_playing(id));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_sound_on_a_bus_with_no_track_is_refused_with_one_warning_for_its_path() {
        let path = "assets/sounds/tone.wav";
        let sound = load(path, wav(16384));
        let mut output = AudioOutput::started(capture(8000));
        output.open_tracks(&music_mixer(1.0));
        let effects = crate::BusName::new("effects").unwrap();
        let warnings = warning_paths(|| {
            for id in 1..=2 {
                let id = SoundId::new(id);
                assert!(!output.play(id, &sound, path, Some(&effects), 1.0, true));
                assert!(!output.is_playing(id));
            }
        });
        assert_eq!(warnings, [path]);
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
        let (server, sound) = sound_server(path, wav(16384));
        let mut mixer = music_mixer(1.0);
        let mut output = AudioOutput::started(capture(8000));
        let id = SoundId::new(1);
        let play = |mixer: &mut crate::AudioMixer, volume| {
            let volume = crate::Volume::new(volume).unwrap();
            mixer.play(id, sound, None, volume, true, crate::FadeSeconds::ZERO);
        };

        play(&mut mixer, 1.0);
        frame(&mut output, &mut mixer, &server, 1.0);
        assert!(render(&mut output, 16).iter().all(|frame| frame.0 > 0.49));
        play(&mut mixer, 0.5);
        frame(&mut output, &mut mixer, &server, 1.0);
        // The old sound fades out over the 80 frames of the 10 ms stop tween.
        render(&mut output, 80);
        let frames = render(&mut output, 16);
        assert!(all_near(&frames, 0.25), "{frames:?}");

        mixer.stop(id, crate::FadeSeconds::ZERO);
        frame(&mut output, &mut mixer, &server, 1.0);
        render(&mut output, 80);
        assert!(render(&mut output, 16)
            .iter()
            .all(|&frame| frame == (0.0, 0.0)));
        assert!(!output.is_playing(id));
    }
}
