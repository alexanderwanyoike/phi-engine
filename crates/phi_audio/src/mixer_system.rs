use phi_asset::{AssetServer, Handle, LoadState};
use phi_core::{Time, World};

use crate::sound_file::SoundFile;
use crate::{AudioMixer, AudioOutput, Sound};

/// `Time.delta` is the frame time, also while the game is paused, so fades run in a pause menu.
pub(crate) fn update_mixer(world: &mut World) {
    let Some(mut mixer) = world.remove_resource::<AudioMixer>() else {
        return;
    };
    let delta = world.get_resource::<Time>().map_or(0.0, |time| time.delta);
    let started = world
        .get_resource::<AudioOutput>()
        .is_some_and(AudioOutput::is_started);
    let server = world.get_resource::<AssetServer>();
    mixer.update(delta, started, |sound| sound_file(server, sound));
    world.insert_resource(mixer);
}

fn sound_file(server: Option<&AssetServer>, sound: Handle<Sound>) -> SoundFile {
    let Some(server) = server else {
        return SoundFile::Failed;
    };
    match server.handle_state(sound) {
        Some(LoadState::Loading) => SoundFile::Loading,
        Some(LoadState::Ready) => {
            server
                .get(sound)
                .map_or(SoundFile::Failed, |sound| SoundFile::Ready {
                    seconds: sound.duration().as_secs_f64(),
                })
        }
        Some(LoadState::Failed(_)) | None => SoundFile::Failed,
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_1_SQRT_2;

    use phi_core::PauseReason;

    use super::*;
    use crate::{AudioSettings, BusName, FadeSeconds, Volume};

    #[test]
    fn a_bus_fade_runs_while_the_game_is_paused() {
        let music = BusName::new("music").unwrap();
        let settings: AudioSettings = toml::from_str("[buses]\nmusic = { volume = 0.0 }").unwrap();
        let mut mixer = AudioMixer::new(&settings);
        mixer.set_bus_volume(
            &music,
            Volume::new(1.0).unwrap(),
            FadeSeconds::new(1.0).unwrap(),
        );
        let mut world = World::new();
        world.insert_resource(mixer);
        let time = world.resource_or_default::<Time>();
        time.delta = 1.0 / 60.0;
        time.paused = Some(PauseReason::Game);

        for _ in 0..30 {
            update_mixer(&mut world);
        }
        let volume = world
            .get_resource::<AudioMixer>()
            .unwrap()
            .bus_volume(&music)
            .unwrap();
        assert!((volume - FRAC_1_SQRT_2).abs() < 1e-4, "{volume}");
    }
}
