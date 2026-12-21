#[cfg(test)]
mod tests {
    use phi_asset::{AssetServer, Handle, MemoryReader};

    use super::*;
    use crate::{AudioSettings, BusName, FadeSeconds, SoundId, SoundState, Volume};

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
        assert!((actual - expected).abs() < 1e-4, "{actual} is not {expected}");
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
        assert!(mixer.set_bus_muted(&bus, true));
        assert_near(mixer.output_volume(id), 0.0);
        assert!(mixer.set_bus_muted(&bus, false));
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
            if frame < 120 {
                assert_eq!(mixer.sound_state(old), Some(SoundState::Stopping));
            }
            step(&mut mixer, 1);
            let power = |id| mixer.output_volume(id).unwrap_or(0.0).powi(2);
            assert!((power(old) + power(new) - 1.0).abs() < 1e-4, "frame {frame}");
        }
        assert_eq!(mixer.sound_state(old), None);
        assert_near(mixer.output_volume(new), 1.0);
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
        assert!(mixer.set_bus_volume(&bus, volume(1.0), seconds(1.0)));
        step(&mut mixer, 30);
        let middle = (0.5_f32.powi(2) * 0.5 + 0.5).sqrt();
        assert_near(mixer.output_volume(id), middle);
        assert!(mixer.set_bus_volume(&bus, volume(0.0), seconds(1.0)));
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
        assert!(!mixer.set_bus_muted(&unknown, true));
        assert!(!mixer.set_bus_volume(&unknown, volume(0.1), FadeSeconds::ZERO));
    }

    #[test]
    fn a_stop_with_no_fade_ends_the_sound_at_once() {
        let mut mixer = AudioMixer::new(&AudioSettings::default());
        let id = SoundId::new(1);
        mixer.play(id, sound(), None, volume(1.0), true, FadeSeconds::ZERO);
        mixer.stop(id, FadeSeconds::ZERO);
        assert_eq!(mixer.sound_state(id), None);
    }
}
