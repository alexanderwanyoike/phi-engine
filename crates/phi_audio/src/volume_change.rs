use std::collections::BTreeMap;

use crate::{BusName, SoundId};

/// A kira track or sound whose volume the output sets.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Target {
    Master,
    Bus(BusName),
    Sound(SoundId),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct VolumeChange {
    pub(crate) target: Target,
    pub(crate) decibels: f32,
}

/// The last volume that kira got for each target, so that only changes go to kira.
#[derive(Debug, Default)]
pub(crate) struct SentVolumes(BTreeMap<Target, f32>);

impl SentVolumes {
    /// Keeps the new volumes, and forgets the targets that are not in `targets`.
    pub(crate) fn changes(
        &mut self,
        targets: impl IntoIterator<Item = (Target, f32)>,
    ) -> Vec<VolumeChange> {
        let mut changes = Vec::new();
        let sent = targets
            .into_iter()
            .map(|(target, volume)| {
                let decibels = decibels(volume);
                if self.0.get(&target) != Some(&decibels) {
                    changes.push(VolumeChange {
                        target: target.clone(),
                        decibels,
                    });
                }
                (target, decibels)
            })
            .collect();
        self.0 = sent;
        changes
    }

    #[cfg(test)]
    pub(crate) fn contains(&self, target: &Target) -> bool {
        self.0.contains_key(target)
    }

    /// A sound that starts plays at its current volume, so it needs no change.
    pub(crate) fn insert(&mut self, target: Target, volume: f32) {
        self.0.insert(target, decibels(volume));
    }
}

/// kira takes decibels and plays -60 dB or less as silence.
pub(crate) fn decibels(volume: f32) -> f32 {
    if volume <= 0.001 {
        kira::Decibels::SILENCE.0
    } else {
        20.0 * volume.log10()
    }
}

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
        assert_change(&changes[0], &Target::Master, 0.0);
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
        assert_change(&changes[0], &Target::Master, -60.0);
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
