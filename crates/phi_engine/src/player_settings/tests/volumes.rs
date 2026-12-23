//! The volumes of the player in the settings file.

use phi_audio::{
    apply_audio_command, AudioCommand, AudioMixer, BusName, FadeSeconds, SetBusArgs, Volume,
};
use phi_core::App;
use phi_storage::{SettingsActions, Storage};
use serde_json::json;

use super::game::{report, save, script_error, settings_file, write_settings_file, Game, DT};

const BUSES: &str = "[audio.buses]\nmusic = { volume = 0.8 }\neffects = {}\n";
const PLAYER: &str = "version = 2\n[audio]\nvolume = 0.5\n[audio.buses]\n\
                      music = { volume = 0.6, muted = true }\n";

fn mixer(app: &App) -> &AudioMixer {
    app.world.get_resource::<AudioMixer>().unwrap()
}

/// The name, the volume and the mute of each bus.
fn buses(app: &App) -> Vec<(&str, f32, bool)> {
    mixer(app)
        .buses()
        .map(|(name, volume, muted)| (name.as_str(), volume, muted))
        .collect()
}

fn fade_music(app: &mut App, volume: f32, seconds: f32) {
    let command = AudioCommand::SetBus(SetBusArgs {
        bus: BusName::new("music").unwrap(),
        volume: Some(Volume::new(volume).unwrap()),
        muted: None,
        seconds: FadeSeconds::new(seconds).unwrap(),
    });
    apply_audio_command(&mut app.world, command).unwrap();
}

#[test]
fn the_saved_volumes_are_in_the_mixer_before_the_first_script_step() {
    let folder = tempfile::tempdir().unwrap();
    write_settings_file(folder.path(), PLAYER);

    let mut app = Game::new(folder.path())
        .tables(BUSES)
        .script("ReadVolumes", &json!({}))
        .start();

    assert_eq!(mixer(&app).volume(), 0.5);
    assert_eq!(buses(&app), [("effects", 1.0, false), ("music", 0.6, true)]);
    app.tick(DT);
    assert_eq!(
        report(&app, "volumes"),
        json!({ "master": 0.5, "music": 0.6, "muted": true })
    );
}

#[test]
fn a_file_with_no_volumes_keeps_the_volumes_of_phi_toml() {
    let folder = tempfile::tempdir().unwrap();
    write_settings_file(folder.path(), "version = 2\n[ui]\ntext_scale = 1.5\n");

    let app = Game::new(folder.path()).tables(BUSES).start();

    assert_eq!(mixer(&app).volume(), 1.0);
    assert_eq!(
        buses(&app),
        [("effects", 1.0, false), ("music", 0.8, false)]
    );
}

#[test]
fn a_script_saves_the_volumes_for_the_next_run() {
    let folder = tempfile::tempdir().unwrap();
    let start = || Game::new(folder.path()).tables(BUSES);
    let mut app = start().script("SaveVolumes", &json!({})).start();
    app.tick(DT);
    save(&mut app);

    let app = start().start();

    assert_eq!(mixer(&app).volume(), 0.5);
    assert_eq!(buses(&app), [("effects", 1.0, false), ("music", 0.6, true)]);
}

#[test]
fn a_save_during_a_fade_writes_the_end_of_the_fade() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).tables(BUSES).start();
    fade_music(&mut app, 0.2, 10.0);
    app.tick(DT);
    assert!(buses(&app)[1].1 > 0.7);

    save(&mut app);

    let text = settings_file(folder.path());
    assert!(
        text.contains("[audio.buses.music]\nvolume = 0.2\n"),
        "{text}"
    );
}

#[test]
fn a_saved_bus_that_the_game_does_not_have_now_goes_at_the_next_save() {
    let folder = tempfile::tempdir().unwrap();
    let saved = "version = 2\n[audio.buses]\nchoir = { volume = 0.1 }\nmusic = { volume = 0.6 }\n";
    write_settings_file(folder.path(), saved);

    let mut started = None;
    let log = phi_test_log::log_text(|| {
        started = Some(Game::new(folder.path()).tables(BUSES).start());
    });

    let mut app = started.unwrap();
    assert!(log.contains("phi.toml has no audio bus choir"), "{log}");
    assert_eq!(
        buses(&app),
        [("effects", 1.0, false), ("music", 0.6, false)]
    );
    assert_eq!(settings_file(folder.path()), saved);
    save(&mut app);
    let text = settings_file(folder.path());
    assert!(!text.contains("choir"), "{text}");
    assert!(text.contains("[audio.buses.music]"), "{text}");
}

#[test]
fn a_reset_gives_the_start_volumes_with_no_mute_and_ends_a_fade() {
    let folder = tempfile::tempdir().unwrap();
    write_settings_file(folder.path(), PLAYER);
    let mut app = Game::new(folder.path()).tables(BUSES).start();
    fade_music(&mut app, 0.1, 10.0);

    let actions = *app.world.get_resource::<SettingsActions>().unwrap();
    (actions.reset)(&mut app.world);
    app.tick(DT);

    assert_eq!(mixer(&app).volume(), 1.0);
    assert_eq!(
        buses(&app),
        [("effects", 1.0, false), ("music", 0.8, false)]
    );
}

#[test]
fn a_step_that_fails_keeps_the_volumes_that_it_changed() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path())
        .tables(BUSES)
        .script("SaveVolumes", &json!({ "fails": true }))
        .start();

    app.tick(DT);
    app.world.resource_or_default::<Storage>().finish();

    let error = script_error(&app).expect("the first step fails");
    assert!(error.contains("This step fails."), "{error}");
    assert_eq!(mixer(&app).volume(), 0.5);
    assert_eq!(buses(&app), [("effects", 1.0, false), ("music", 0.6, true)]);
    let text = settings_file(folder.path());
    assert!(
        text.contains("[audio.buses.music]\nvolume = 0.6\n"),
        "{text}"
    );
}
