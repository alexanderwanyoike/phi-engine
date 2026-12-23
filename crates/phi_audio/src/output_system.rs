use phi_asset::{AssetServer, Handle, LoadState};
use phi_core::{Time, World};

use crate::sound_event::{EndReason, SoundEvent};
use crate::sound_warnings::SoundWarnings;
use crate::{AudioMixer, AudioOutput, AudioStats, Sound};

/// Runs after `update_mixer`, so kira gets the state of the mixer in the same frame.
pub(crate) fn sync_output(world: &mut World) {
    let Some(mut mixer) = world.remove_resource::<AudioMixer>() else {
        return;
    };
    let events = mixer.take_events();
    let delta = world.get_resource::<Time>().map_or(0.0, |time| time.delta);
    let mut output = world.remove_resource::<AudioOutput>().unwrap_or_default();
    let mut warnings = world.remove_resource::<SoundWarnings>().unwrap_or_default();
    let mut stats = world.remove_resource::<AudioStats>().unwrap_or_default();
    if let Some(server) = world.get_resource::<AssetServer>() {
        let synced = output.sync_output(&events, &mixer, server, delta);
        for &sound in &synced.played {
            count_play(&mut stats, server, sound);
        }
        for event in &events {
            if let SoundEvent::Ended {
                sound,
                reason: EndReason::Failed,
                ..
            } = *event
            {
                warn_failed(&mut warnings, server, sound);
            }
        }
        for sound in mixer.waiting_one_shots() {
            warn_late(&mut warnings, server, sound);
        }
    }
    world.insert_resource(stats);
    world.insert_resource(warnings);
    world.insert_resource(output);
    world.insert_resource(mixer);
}

fn count_play(stats: &mut AudioStats, server: &AssetServer, sound: Handle<Sound>) {
    stats.total_played += 1;
    stats.last_sound = server.path(sound).map(ToString::to_string);
    stats.last_sound_seconds = server
        .get(sound)
        .map(|sound| sound.duration().as_secs_f64());
}

/// The check runs at the end of the frame, so a play that a stop cancels in its step gives no
/// warning.
fn warn_late(warnings: &mut SoundWarnings, server: &AssetServer, sound: Handle<Sound>) {
    if server.handle_state(sound) != Some(LoadState::Loading) {
        return;
    }
    let Some(path) = server.path(sound).map(ToString::to_string) else {
        return;
    };
    if warnings.first_late(&path) {
        tracing::warn!(%path, "Sound is not ready. Call Assets.preload() before play.");
    }
}

/// phi_asset logs the error of a file that does not load, so a play of it gives no second line.
fn warn_failed(warnings: &mut SoundWarnings, server: &AssetServer, sound: Handle<Sound>) {
    if matches!(server.handle_state(sound), Some(LoadState::Failed(_))) {
        return;
    }
    let Some(path) = server.path(sound).map(ToString::to_string) else {
        return;
    };
    if warnings.first_failed(&path) {
        tracing::warn!(%path, "Cannot play sound. The sound data is not available.");
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::time::Duration;

    use phi_asset::{AssetPath, MemoryReader};
    use phi_core::App;

    use super::*;
    use crate::test_files::{play, stop, warning_paths, wav};
    use crate::{AudioPlugin, SoundId};

    #[test]
    fn a_sound_that_does_not_load_gives_one_log_line() {
        let path = "assets/sounds/broken.wav";
        let reader = MemoryReader::default();
        reader.insert(path, vec![1, 2, 3]).unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .add_plugin(AudioPlugin { headless: true });

        let log = phi_test_log::log_text_at(tracing::Level::WARN, || {
            let server = app.world.get_resource_mut::<AssetServer>().unwrap();
            let sound = server.load::<Sound>(path).unwrap();
            let ready = [AssetPath::new(path).unwrap()];
            assert!(server.wait_ready(&ready, Duration::from_secs(2)).is_err());
            for id in 1..=3 {
                play(&mut app.world, SoundId::new(id), sound, true);
                app.tick(1.0 / 60.0);
            }
        });
        let lines = log.lines().filter(|line| line.contains(path)).count();
        assert_eq!(lines, 1, "{log}");
        assert!(!crate::is_sound_active(&app.world, SoundId::new(3)));
    }

    /// The app has no `AssetPlugin`, so no system polls the reader and the file stays loading.
    fn loading_sound(path: &str) -> (App, Handle<Sound>) {
        let reader = MemoryReader::default();
        reader.insert(path, wav(1)).unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .add_plugin(AudioPlugin { headless: true });
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        let sound = server.load::<Sound>(path).unwrap();
        (app, sound)
    }

    #[test]
    fn a_play_of_a_file_that_still_loads_warns_once_for_its_path() {
        let path = "assets/sounds/jump.wav";
        let (mut app, sound) = loading_sound(path);
        let warnings = warning_paths(|| {
            for id in 1..=2 {
                play(&mut app.world, SoundId::new(id), sound, false);
                app.tick(1.0 / 60.0);
            }
        });
        assert_eq!(warnings, [path]);
    }

    #[test]
    fn a_loop_of_a_file_that_still_loads_logs_no_warning_and_starts_when_the_file_is_ready() {
        let path = "assets/music/theme.wav";
        let (mut app, sound) = loading_sound(path);
        let music = SoundId::new(1);
        let warnings = warning_paths(|| {
            play(&mut app.world, music, sound, true);
            app.tick(1.0 / 60.0);
            let server = app.world.get_resource_mut::<AssetServer>().unwrap();
            let ready = [AssetPath::new(path).unwrap()];
            server.wait_ready(&ready, Duration::from_secs(2)).unwrap();
            app.tick(1.0 / 60.0);
        });
        assert_eq!(warnings, Vec::<String>::new());
        assert!(app
            .world
            .get_resource::<AudioOutput>()
            .unwrap()
            .is_playing(music));
    }

    #[test]
    fn a_play_that_is_stopped_in_its_step_gives_no_warning() {
        let path = "assets/sounds/jump.wav";
        let (mut app, sound) = loading_sound(path);
        let warnings = warning_paths(|| {
            play(&mut app.world, SoundId::new(1), sound, false);
            stop(&mut app.world, SoundId::new(1));
            app.tick(1.0 / 60.0);
        });
        assert_eq!(warnings, Vec::<String>::new());
    }
}
