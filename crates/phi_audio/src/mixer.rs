use std::collections::BTreeMap;

use phi_asset::Handle;

use crate::level::Level;
use crate::mixer_bus::MixerBus;
use crate::mixer_sound::MixerSound;
use crate::sound_event::{EndReason, SoundEvent};
use crate::sound_file::SoundFile;
use crate::volume_change::Target;
use crate::{
    AudioError, AudioSettings, BusFade, BusName, FadeSeconds, Sound, SoundEntry, SoundId,
    SoundState, Volume,
};

/// The master volume, the buses and the sounds. It is the one truth that the output, the script
/// getters and the tests read. It has no `Default`, so the master volume cannot start at 0.
#[derive(Debug)]
pub struct AudioMixer {
    volume: f32,
    buses: BTreeMap<BusName, MixerBus>,
    sounds: BTreeMap<SoundId, MixerSound>,
    /// The starts and ends since the last `take_events`, in order.
    events: Vec<SoundEvent>,
}

impl AudioMixer {
    /// A master volume of 1 and the start volumes of the buses of `phi.toml`.
    pub fn new(settings: &AudioSettings) -> Self {
        let buses = settings
            .buses()
            .iter()
            .map(|(name, bus)| {
                let bus = MixerBus {
                    level: Level::new(bus.volume.get()),
                    muted: false,
                };
                (name.clone(), bus)
            })
            .collect();
        Self {
            volume: 1.0,
            buses,
            sounds: BTreeMap::new(),
            events: Vec::new(),
        }
    }

    /// The level of the sound times the level of its bus (0 when muted) times the master volume.
    pub fn output_volume(&self, id: SoundId) -> Option<f32> {
        let sound = self.sounds.get(&id)?;
        let bus = sound.bus.as_ref().map_or(1.0, |name| {
            self.buses.get(name).map_or(0.0, MixerBus::output)
        });
        Some(sound.level.value() * bus * self.volume)
    }

    /// The master volume.
    pub fn volume(&self) -> f32 {
        self.volume
    }

    /// The name, the current volume and the mute of each bus of `phi.toml`, in name order.
    pub fn buses(&self) -> impl Iterator<Item = (&BusName, f32, bool)> {
        self.buses
            .iter()
            .map(|(name, bus)| (name, bus.level.value(), bus.muted))
    }

    /// The current volume of a bus, with no mute.
    pub fn bus_volume(&self, bus: &BusName) -> Option<f32> {
        self.buses.get(bus).map(|bus| bus.level.value())
    }

    /// The fade of the volume of a bus. None when the bus does not fade or is not in the mixer.
    pub fn bus_fade(&self, bus: &BusName) -> Option<BusFade> {
        let level = &self.buses.get(bus)?.level;
        let seconds_left = level.seconds_left()?;
        Some(BusFade {
            to: level.target(),
            seconds_left,
        })
    }

    /// True when the bus is muted. A mute keeps the volume of the bus.
    pub fn bus_muted(&self, bus: &BusName) -> Option<bool> {
        self.buses.get(bus).map(|bus| bus.muted)
    }

    /// The current volume of a sound, with no bus and no master volume.
    pub fn sound_volume(&self, id: SoundId) -> Option<f32> {
        self.sounds.get(&id).map(|sound| sound.level.value())
    }

    pub fn sound_state(&self, id: SoundId) -> Option<SoundState> {
        self.sounds.get(&id).map(|sound| sound.state)
    }

    /// Each sound that waits, plays or stops with a fade, in ID order.
    pub fn sounds(&self) -> impl Iterator<Item = SoundEntry<'_>> {
        self.sounds.iter().map(|(&id, sound)| SoundEntry {
            id,
            sound: sound.sound,
            bus: sound.bus.as_ref(),
            volume: sound.level.value(),
            output_volume: self.output_volume(id).unwrap_or(0.0),
            state: sound.state,
            looped: sound.looped,
            seconds: sound.elapsed,
        })
    }

    /// The files of the sounds that wait to start.
    pub(crate) fn waiting_sounds(&self) -> impl Iterator<Item = Handle<Sound>> + '_ {
        self.sounds
            .values()
            .filter(|sound| sound.state == SoundState::Waiting)
            .map(|sound| sound.sound)
    }

    /// True while the sound waits, plays or stops with a fade.
    pub fn is_active(&self, id: SoundId) -> bool {
        self.sounds.contains_key(&id)
    }

    /// `play`, `set_bus_volume` and `set_bus_muted` need a bus that this check accepts. They do not
    /// check it again.
    pub(crate) fn check_bus(&self, bus: &BusName) -> Result<(), AudioError> {
        if self.buses.contains_key(bus) {
            return Ok(());
        }
        Err(AudioError::UnknownBus {
            bus: bus.clone(),
            known: self.buses.keys().cloned().collect(),
        })
    }

    pub(crate) fn play(
        &mut self,
        id: SoundId,
        sound: Handle<Sound>,
        bus: Option<BusName>,
        volume: Volume,
        looped: bool,
        fade_in: FadeSeconds,
    ) {
        let mut level = Level::new(0.0);
        level.fade_to(volume.get(), fade_in);
        let sound = MixerSound {
            sound,
            bus,
            level,
            looped,
            state: SoundState::Waiting,
            elapsed: 0.0,
            duration: 0.0,
        };
        if let Some(old) = self.sounds.insert(id, sound) {
            self.end(id, &old, EndReason::Stopped);
        }
    }

    /// A stop of a sound that waits, or a stop with no fade, ends the sound at once, also during
    /// a stop fade. A second stop with a fade does not change a stop fade.
    pub(crate) fn stop(&mut self, id: SoundId, fade: FadeSeconds) {
        let Some(sound) = self.sounds.get_mut(&id) else {
            return;
        };
        if fade.get() == 0.0 || sound.state == SoundState::Waiting {
            if let Some(sound) = self.sounds.remove(&id) {
                self.end(id, &sound, EndReason::Stopped);
            }
        } else if sound.state == SoundState::Playing {
            sound.level.fade_to(0.0, fade);
            sound.state = SoundState::Stopping;
        }
    }

    /// Stops each sound of the bus, as `stop` does.
    pub(crate) fn stop_bus(&mut self, bus: &BusName, fade: FadeSeconds) {
        let ids: Vec<SoundId> = self
            .sounds
            .iter()
            .filter(|(_, sound)| sound.bus.as_ref() == Some(bus))
            .map(|(&id, _)| id)
            .collect();
        for id in ids {
            self.stop(id, fade);
        }
    }

    /// The stop fade of a stopping sound has priority over a volume change.
    pub(crate) fn set_sound_volume(&mut self, id: SoundId, volume: Volume, seconds: FadeSeconds) {
        if let Some(sound) = self.sounds.get_mut(&id) {
            if sound.state != SoundState::Stopping {
                sound.level.fade_to(volume.get(), seconds);
            }
        }
    }

    pub(crate) fn set_volume(&mut self, volume: Volume) {
        self.volume = volume.get();
    }

    pub(crate) fn set_bus_volume(&mut self, bus: &BusName, volume: Volume, seconds: FadeSeconds) {
        if let Some(bus) = self.buses.get_mut(bus) {
            bus.level.fade_to(volume.get(), seconds);
        }
    }

    pub(crate) fn set_bus_muted(&mut self, bus: &BusName, muted: bool) {
        if let Some(bus) = self.buses.get_mut(bus) {
            bus.muted = muted;
        }
    }

    /// The volume of each kira target: the master volume on the master track, the volume of each
    /// bus on its track (0 when muted), and the level of each sound that plays.
    pub(crate) fn output_targets(&self) -> impl Iterator<Item = (Target, f32)> + '_ {
        let buses = self
            .buses
            .iter()
            .map(|(name, bus)| (Target::Bus(name.clone()), bus.output()));
        let sounds = self
            .sounds
            .iter()
            .filter(|(_, sound)| sound.state != SoundState::Waiting)
            .map(|(&id, sound)| (Target::Sound(id), sound.level.value()));
        std::iter::once((Target::Master, self.volume))
            .chain(buses)
            .chain(sounds)
    }

    /// Advances one frame: the fades (also of the sounds that wait), the starts, the end of
    /// each one-shot at the duration of its file and the end of each stop fade.
    pub(crate) fn update(
        &mut self,
        delta: f32,
        started: bool,
        file: impl Fn(Handle<Sound>) -> SoundFile,
    ) {
        for bus in self.buses.values_mut() {
            bus.level.advance(delta);
        }
        let events = &mut self.events;
        self.sounds.retain(|&id, sound| {
            let step = sound.update(delta, started, &file);
            if step.started {
                events.push(SoundEvent::Started {
                    id,
                    sound: sound.sound,
                    bus: sound.bus.clone(),
                    volume: sound.level.value(),
                    looped: sound.looped,
                });
            }
            step.ended.is_none_or(|reason| {
                events.push(SoundEvent::Ended {
                    id,
                    sound: sound.sound,
                    reason,
                });
                false
            })
        });
    }

    pub(crate) fn take_events(&mut self) -> Vec<SoundEvent> {
        std::mem::take(&mut self.events)
    }

    fn end(&mut self, id: SoundId, sound: &MixerSound, reason: EndReason) {
        self.events.push(SoundEvent::Ended {
            id,
            sound: sound.sound,
            reason,
        });
    }
}

#[cfg(test)]
mod tests {
    use phi_asset::{AssetServer, Handle, MemoryReader};

    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn settings() -> AudioSettings {
        toml::from_str("[buses]\nmusic = { volume = 0.5 }\neffects = {}").unwrap()
    }

    fn sound() -> Handle<crate::Sound> {
        AssetServer::new(MemoryReader::default())
            .load("assets/sounds/tone.wav")
            .unwrap()
    }

    fn music() -> Option<BusName> {
        Some(BusName::new("music").unwrap())
    }

    fn volume(value: f32) -> Volume {
        Volume::new(value).unwrap()
    }

    fn seconds(value: f32) -> FadeSeconds {
        FadeSeconds::new(value).unwrap()
    }

    /// Every file is ready and plays for 2 s.
    fn step(mixer: &mut AudioMixer, frames: usize) {
        for _ in 0..frames {
            mixer.update(FRAME, true, |_| SoundFile::Ready { seconds: 2.0 });
        }
    }

    fn assert_near(actual: Option<f32>, expected: f32) {
        let actual = actual.expect("the sound is in the mixer");
        assert!(
            (actual - expected).abs() < 1e-4,
            "{actual} is not {expected}"
        );
    }

    #[test]
    fn a_music_bus_at_half_and_a_sound_at_0_8_give_0_4() {
        let mut mixer = AudioMixer::new(&settings());
        let id = SoundId::new(1);
        mixer.play(id, sound(), music(), volume(0.8), true, FadeSeconds::ZERO);
        assert_near(mixer.output_volume(id), 0.4);
    }

    #[test]
    fn a_mute_gives_0_and_an_unmute_gives_the_volume_again() {
        let mut mixer = AudioMixer::new(&settings());
        let id = SoundId::new(1);
        let bus = music().unwrap();
        mixer.play(id, sound(), music(), volume(0.8), true, FadeSeconds::ZERO);
        mixer.set_bus_muted(&bus, true);
        assert_near(mixer.output_volume(id), 0.0);
        mixer.set_bus_muted(&bus, false);
        assert_near(mixer.output_volume(id), 0.4);
    }

    #[test]
    fn a_fade_from_0_to_1_over_1_s_follows_the_equal_power_curve() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), true, seconds(1.0));
        assert_near(mixer.output_volume(id), 0.0);
        step(&mut mixer, 30);
        assert_near(mixer.output_volume(id), std::f32::consts::FRAC_1_SQRT_2);
        step(&mut mixer, 30);
        assert_near(mixer.output_volume(id), 1.0);
    }

    #[test]
    fn a_crossfade_keeps_the_sum_of_powers_at_1_and_ends_the_old_sound() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let old = SoundId::new(1);
        let new = SoundId::new(2);
        mixer.play(old, sound(), None, volume(1.0), true, FadeSeconds::ZERO);
        step(&mut mixer, 1);
        mixer.stop(old, seconds(2.0));
        mixer.play(new, sound(), None, volume(1.0), true, seconds(2.0));
        for frame in 1..=120 {
            assert_eq!(mixer.sound_state(old), Some(SoundState::Stopping));
            step(&mut mixer, 1);
            let power = |id| mixer.output_volume(id).unwrap_or(0.0).powi(2);
            assert!(
                (power(old) + power(new) - 1.0).abs() < 1e-4,
                "frame {frame}"
            );
        }
        assert_eq!(mixer.sound_state(old), None);
        assert_near(mixer.output_volume(new), 1.0);
    }

    fn started(id: SoundId, volume: f32, looped: bool) -> SoundEvent {
        SoundEvent::Started {
            id,
            sound: sound(),
            bus: None,
            volume,
            looped,
        }
    }

    fn ended(id: SoundId, reason: EndReason) -> SoundEvent {
        SoundEvent::Ended {
            id,
            sound: sound(),
            reason,
        }
    }

    #[test]
    fn the_mixer_gives_the_start_and_the_end_of_a_one_shot() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), false, FadeSeconds::ZERO);
        assert_eq!(mixer.take_events(), []);
        step(&mut mixer, 1);
        assert_eq!(mixer.take_events(), [started(id, 1.0, false)]);
        step(&mut mixer, 118);
        assert_eq!(mixer.take_events(), []);
        step(&mut mixer, 1);
        assert_eq!(mixer.take_events(), [ended(id, EndReason::Finished)]);
    }

    #[test]
    fn a_one_shot_shorter_than_a_frame_starts_and_ends_in_one_update() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), false, FadeSeconds::ZERO);
        mixer.update(FRAME, true, |_| SoundFile::Ready { seconds: 0.002 });
        assert_eq!(
            mixer.take_events(),
            [started(id, 1.0, false), ended(id, EndReason::Finished)]
        );
    }

    #[test]
    fn a_stop_ends_a_sound_for_the_stopped_reason() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let (at_once, faded, waiting) = (SoundId::new(1), SoundId::new(2), SoundId::new(3));
        for id in [at_once, faded] {
            mixer.play(id, sound(), None, volume(1.0), true, FadeSeconds::ZERO);
        }
        step(&mut mixer, 1);
        mixer.take_events();
        mixer.play(waiting, sound(), None, volume(1.0), true, FadeSeconds::ZERO);
        mixer.stop(at_once, FadeSeconds::ZERO);
        mixer.stop(faded, seconds(1.0));
        mixer.stop(waiting, FadeSeconds::ZERO);
        assert_eq!(
            mixer.take_events(),
            [
                ended(at_once, EndReason::Stopped),
                ended(waiting, EndReason::Stopped)
            ]
        );
        step(&mut mixer, 60);
        assert_eq!(mixer.take_events(), [ended(faded, EndReason::Stopped)]);
    }

    #[test]
    fn a_new_play_with_the_same_id_stops_the_old_sound() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), true, FadeSeconds::ZERO);
        step(&mut mixer, 1);
        mixer.take_events();
        mixer.play(id, sound(), None, volume(0.5), true, FadeSeconds::ZERO);
        step(&mut mixer, 1);
        assert_eq!(
            mixer.take_events(),
            [ended(id, EndReason::Stopped), started(id, 0.5, true)]
        );
    }

    #[test]
    fn a_load_error_ends_a_sound_for_the_failed_reason() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), true, FadeSeconds::ZERO);
        mixer.update(FRAME, true, |_| SoundFile::Failed);
        assert_eq!(mixer.take_events(), [ended(id, EndReason::Failed)]);
    }

    #[test]
    fn a_one_shot_ends_at_the_duration_of_its_file() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), false, FadeSeconds::ZERO);
        step(&mut mixer, 119);
        assert_eq!(mixer.sound_state(id), Some(SoundState::Playing));
        step(&mut mixer, 1);
        assert_eq!(mixer.sound_state(id), None);
    }

    #[test]
    fn a_two_second_sound_ends_on_frame_100_at_50_frames_a_second() {
        const FRAME_50: f32 = 1.0 / 50.0;
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let one_shot = SoundId::new(1);
        let stopped = SoundId::new(2);
        mixer.play(
            one_shot,
            sound(),
            None,
            volume(1.0),
            false,
            FadeSeconds::ZERO,
        );
        mixer.play(stopped, sound(), None, volume(1.0), true, FadeSeconds::ZERO);
        mixer.update(0.0, true, |_| SoundFile::Ready { seconds: 2.0 });
        mixer.stop(stopped, seconds(2.0));
        for _ in 0..100 {
            mixer.update(FRAME_50, true, |_| SoundFile::Ready { seconds: 2.0 });
        }
        assert_eq!(mixer.sound_state(one_shot), None);
        assert_eq!(mixer.sound_state(stopped), None);
    }

    #[test]
    fn a_one_shot_keeps_the_duration_of_its_file_at_its_start() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), false, FadeSeconds::ZERO);
        step(&mut mixer, 1);
        for _ in 1..119 {
            mixer.update(FRAME, true, |_| SoundFile::Failed);
        }
        assert_eq!(mixer.sound_state(id), Some(SoundState::Playing));
        mixer.update(FRAME, true, |_| SoundFile::Failed);
        assert_eq!(mixer.sound_state(id), None);
    }

    #[test]
    fn a_one_shot_before_the_output_starts_is_dropped() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), false, FadeSeconds::ZERO);
        mixer.update(FRAME, false, |_| SoundFile::Ready { seconds: 2.0 });
        assert_eq!(mixer.sound_state(id), None);
    }

    #[test]
    fn a_sound_waits_for_its_file_and_for_the_output() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), true, FadeSeconds::ZERO);
        mixer.update(FRAME, true, |_| SoundFile::Loading);
        assert_eq!(mixer.sound_state(id), Some(SoundState::Waiting));
        mixer.update(FRAME, false, |_| SoundFile::Ready { seconds: 2.0 });
        assert_eq!(mixer.sound_state(id), Some(SoundState::Waiting));
        mixer.update(FRAME, true, |_| SoundFile::Ready { seconds: 2.0 });
        assert_eq!(mixer.sound_state(id), Some(SoundState::Playing));
        mixer.update(FRAME, true, |_| SoundFile::Failed);
        assert_eq!(mixer.sound_state(id), Some(SoundState::Playing));
    }

    #[test]
    fn a_load_error_ends_a_waiting_sound() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), true, FadeSeconds::ZERO);
        mixer.update(FRAME, true, |_| SoundFile::Failed);
        assert_eq!(mixer.sound_state(id), None);

        let before_the_output = SoundId::new(2);
        mixer.play(
            before_the_output,
            sound(),
            None,
            volume(1.0),
            true,
            FadeSeconds::ZERO,
        );
        mixer.update(FRAME, false, |_| SoundFile::Failed);
        assert_eq!(mixer.sound_state(before_the_output), None);
    }

    #[test]
    fn a_fade_runs_while_the_sound_waits() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), true, seconds(1.0));
        for _ in 0..60 {
            mixer.update(FRAME, false, |_| SoundFile::Loading);
        }
        assert_eq!(mixer.sound_state(id), Some(SoundState::Waiting));
        assert_near(mixer.output_volume(id), 1.0);
    }

    #[test]
    fn a_set_during_a_fade_ends_the_fade() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), true, seconds(1.0));
        step(&mut mixer, 30);
        mixer.set_sound_volume(id, volume(0.3), FadeSeconds::ZERO);
        assert_near(mixer.output_volume(id), 0.3);
        step(&mut mixer, 30);
        assert_near(mixer.output_volume(id), 0.3);
    }

    #[test]
    fn a_new_fade_starts_from_the_current_value() {
        let mut mixer = AudioMixer::new(&settings());
        let bus = music().unwrap();
        let id = SoundId::new(1);
        mixer.play(id, sound(), music(), volume(1.0), true, FadeSeconds::ZERO);
        mixer.set_bus_volume(&bus, volume(1.0), seconds(1.0));
        step(&mut mixer, 30);
        let middle = (0.5_f32.powi(2) * 0.5 + 0.5).sqrt();
        assert_near(mixer.output_volume(id), middle);
        mixer.set_bus_volume(&bus, volume(0.0), seconds(1.0));
        assert_near(mixer.output_volume(id), middle);
        step(&mut mixer, 60);
        assert_near(mixer.output_volume(id), 0.0);
    }

    #[test]
    fn the_master_volume_scales_every_sound_and_an_unknown_bus_is_refused() {
        let mut mixer = AudioMixer::new(&settings());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(0.8), true, FadeSeconds::ZERO);
        mixer.set_volume(volume(0.5));
        assert_near(mixer.output_volume(id), 0.4);
        let unknown = BusName::new("voice").unwrap();
        assert!(matches!(
            mixer.check_bus(&unknown),
            Err(AudioError::UnknownBus { .. })
        ));
    }

    #[test]
    fn the_mixer_gives_the_master_volume_the_buses_and_the_volume_of_a_sound() {
        let mut mixer = AudioMixer::new(&settings());
        let music = music().unwrap();
        let effects = BusName::new("effects").unwrap();
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(0.8), true, FadeSeconds::ZERO);
        mixer.set_volume(volume(0.9));
        mixer.set_bus_muted(&music, true);
        assert_eq!(mixer.volume(), 0.9);
        assert_eq!(mixer.bus_muted(&music), Some(true));
        assert_eq!(mixer.bus_muted(&effects), Some(false));
        assert_eq!(mixer.bus_muted(&BusName::new("voice").unwrap()), None);
        assert_eq!(mixer.sound_volume(id), Some(0.8));
        assert_eq!(mixer.sound_volume(SoundId::new(2)), None);
    }

    #[test]
    fn the_mixer_gives_the_name_volume_and_mute_of_each_bus_in_name_order() {
        let mut mixer = AudioMixer::new(&settings());
        let music = music().unwrap();
        let effects = BusName::new("effects").unwrap();
        mixer.set_bus_muted(&music, true);
        assert_eq!(
            mixer.buses().collect::<Vec<_>>(),
            [(&effects, 1.0, false), (&music, 0.5, true)]
        );
    }

    #[test]
    fn a_stop_with_no_fade_ends_the_sound_at_once() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), true, FadeSeconds::ZERO);
        mixer.stop(id, FadeSeconds::ZERO);
        assert_eq!(mixer.sound_state(id), None);
    }

    #[test]
    fn the_mixer_gives_each_sound_with_its_file_bus_volumes_state_loop_and_seconds() {
        let mut mixer = AudioMixer::new(&settings());
        let (on_music, alone) = (SoundId::new(1), SoundId::new(2));
        mixer.play(
            on_music,
            sound(),
            music(),
            volume(0.8),
            true,
            FadeSeconds::ZERO,
        );
        step(&mut mixer, 30);
        mixer.play(alone, sound(), None, volume(0.6), false, FadeSeconds::ZERO);
        let music = music().unwrap();
        let mut sounds: Vec<SoundEntry> = mixer.sounds().collect();
        assert!((sounds[0].seconds - 0.5).abs() < 1e-6, "{sounds:?}");
        sounds[0].seconds = 0.5;
        assert_eq!(
            sounds,
            [
                SoundEntry {
                    id: on_music,
                    sound: sound(),
                    bus: Some(&music),
                    volume: 0.8,
                    output_volume: 0.4,
                    state: SoundState::Playing,
                    looped: true,
                    seconds: 0.5,
                },
                SoundEntry {
                    id: alone,
                    sound: sound(),
                    bus: None,
                    volume: 0.6,
                    output_volume: 0.6,
                    state: SoundState::Waiting,
                    looped: false,
                    seconds: 0.0,
                },
            ]
        );
    }

    #[test]
    fn the_mixer_gives_the_target_and_the_seconds_left_of_a_bus_fade() {
        let mut mixer = AudioMixer::new(&settings());
        let music = music().unwrap();
        let effects = BusName::new("effects").unwrap();
        mixer.set_bus_volume(&music, volume(1.0), seconds(1.0));
        step(&mut mixer, 15);
        let fade = mixer.bus_fade(&music).expect("the music bus fades");
        assert_eq!(fade.to, 1.0);
        assert!((fade.seconds_left - 0.75).abs() < 1e-4, "{fade:?}");
        assert_eq!(mixer.bus_fade(&effects), None);
        assert_eq!(mixer.bus_fade(&BusName::new("voice").unwrap()), None);
        step(&mut mixer, 45);
        assert_eq!(mixer.bus_fade(&music), None);
    }
}
