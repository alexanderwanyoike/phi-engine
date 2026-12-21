#[cfg(test)]
mod tests {
    use phi_asset::{AssetServer, MemoryReader};

    use super::*;
    use crate::sound_file::SoundFile;
    use crate::{AudioMixer, AudioSettings, BusName, FadeSeconds, SoundId, Volume};

    fn mixer() -> AudioMixer {
        let settings: AudioSettings = toml::from_str("[buses]\nmusic = {}").unwrap();
        AudioMixer::new(&settings)
    }

    fn music() -> BusName {
        BusName::new("music").unwrap()
    }

    fn volume(value: f32) -> Volume {
        Volume::new(value).unwrap()
    }

    fn assert_change(change: &VolumeChange, target: &Target, decibels: f32) {
        assert_eq!(&change.target, target);
        assert!(
            (change.decibels - decibels).abs() < 1e-3,
            "{} is not {decibels}",
            change.decibels
        );
    }

    #[test]
    fn the_first_frame_sends_the_master_volume_and_each_bus() {
        let mixer = mixer();
        let changes = SentVolumes::default().changes(mixer.output_targets());
        assert_eq!(changes.len(), 2, "{changes:?}");
        assert_change(&changes[0], &Target::Main, 0.0);
        assert_change(&changes[1], &Target::Bus(music()), 0.0);
    }

    #[test]
    fn a_bus_at_half_volume_gives_one_change_to_its_track_and_then_none() {
        let mut mixer = mixer();
        let mut sent = SentVolumes::default();
        sent.changes(mixer.output_targets());
        mixer.set_bus_volume(&music(), volume(0.5), FadeSeconds::ZERO);

        let changes = sent.changes(mixer.output_targets());
        assert_eq!(changes.len(), 1, "{changes:?}");
        assert_change(&changes[0], &Target::Bus(music()), -6.0206);
        assert_eq!(sent.changes(mixer.output_targets()), []);
    }

    #[test]
    fn a_volume_of_0_and_a_muted_bus_are_kira_silence() {
        let mut mixer = mixer();
        let mut sent = SentVolumes::default();
        sent.changes(mixer.output_targets());
        mixer.set_volume(volume(0.0));
        mixer.set_bus_muted(&music(), true);

        let changes = sent.changes(mixer.output_targets());
        assert_eq!(changes.len(), 2, "{changes:?}");
        assert_change(&changes[0], &Target::Main, -60.0);
        assert_change(&changes[1], &Target::Bus(music()), -60.0);
    }

    #[test]
    fn a_sound_has_a_target_for_its_own_level_after_its_start() {
        let mut mixer = mixer();
        let mut sent = SentVolumes::default();
        sent.changes(mixer.output_targets());
        let id = SoundId::new(1);
        let sound = AssetServer::new(MemoryReader::default())
            .load("assets/sounds/tone.wav")
            .unwrap();
        mixer.play(
            id,
            sound,
            Some(music()),
            volume(0.8),
            true,
            FadeSeconds::ZERO,
        );
        assert_eq!(sent.changes(mixer.output_targets()), []);

        mixer.update(1.0 / 60.0, true, |_| SoundFile::Ready { seconds: 1.0 });
        let changes = sent.changes(mixer.output_targets());
        assert_eq!(changes.len(), 1, "{changes:?}");
        assert_change(&changes[0], &Target::Sound(id), -1.9382);
    }
}
