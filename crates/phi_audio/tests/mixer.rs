use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, Handle, MemoryReader};
use phi_audio::{
    apply_audio_command, is_sound_active, AudioCommand, AudioError, AudioMixer, AudioPlugin,
    AudioSettings, BusName, FadeSeconds, PlaySoundArgs, SetBusArgs, Sound, SoundId, SoundState,
    Volume,
};
use phi_core::{App, PauseReason, Time};

const FRAME: f32 = 1.0 / 60.0;
const PATH: &str = "assets/sounds/one-second.wav";

/// One second of a quiet tone at 8 kHz.
fn one_second() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 8000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::new(&mut bytes, spec).unwrap();
    for _ in 0..8000 {
        writer.write_sample(100i16).unwrap();
    }
    writer.finalize().unwrap();
    bytes.into_inner()
}

fn app(settings: AudioSettings) -> (App, Handle<Sound>) {
    let reader = MemoryReader::default();
    reader.insert(PATH, one_second()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .insert_resource(settings)
        .add_plugin(AudioPlugin { headless: true });
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let sound = server.load::<Sound>(PATH).unwrap();
    server
        .wait_ready(&[AssetPath::new(PATH).unwrap()], Duration::from_secs(2))
        .unwrap();
    (app, sound)
}

fn play(app: &mut App, id: SoundId, sound: Handle<Sound>) {
    let command = AudioCommand::Play(PlaySoundArgs {
        id,
        sound,
        bus: None,
        volume: Volume::new(0.8).unwrap(),
        looped: false,
        fade_in: FadeSeconds::ZERO,
    });
    apply_audio_command(&mut app.world, command).unwrap();
}

fn state(app: &App, id: SoundId) -> Option<SoundState> {
    app.world
        .get_resource::<AudioMixer>()
        .unwrap()
        .sound_state(id)
}

#[test]
fn the_plugin_makes_the_mixer_from_the_buses_of_phi_toml() {
    let settings: AudioSettings = toml::from_str("[buses]\nmusic = { volume = 0.5 }").unwrap();
    let (app, _) = app(settings);
    let mixer = app.world.get_resource::<AudioMixer>().unwrap();
    let music = BusName::new("music").unwrap();
    assert_eq!(mixer.bus_volume(&music), Some(0.5));
}

#[test]
fn the_plugin_keeps_default_settings_when_the_app_has_none() {
    let mut app = App::new();
    app.add_plugin(AudioPlugin { headless: true });
    assert_eq!(
        app.world.get_resource::<AudioSettings>(),
        Some(&AudioSettings::default())
    );
    assert!(app.world.get_resource::<AudioMixer>().is_some());
}

#[test]
fn a_played_one_shot_is_in_the_mixer_until_the_end_of_its_file() {
    let (mut app, sound) = app(AudioSettings::default());
    let id = SoundId::new(1);
    play(&mut app, id, sound);
    app.tick(FRAME);
    assert_eq!(state(&app, id), Some(SoundState::Playing));
    let mixer = app.world.get_resource::<AudioMixer>().unwrap();
    assert!((mixer.output_volume(id).unwrap() - 0.8).abs() < 1e-6);
    assert!(is_sound_active(&app.world, id));
    for _ in 1..59 {
        app.tick(FRAME);
    }
    assert_eq!(state(&app, id), Some(SoundState::Playing));
    app.tick(FRAME);
    assert_eq!(state(&app, id), None);
    assert!(!is_sound_active(&app.world, id));
}

#[test]
fn the_mixer_runs_on_the_frame_time_while_the_game_is_paused() {
    let (mut app, sound) = app(AudioSettings::default());
    app.world.resource_or_default::<Time>().paused = Some(PauseReason::Game);
    let id = SoundId::new(1);
    play(&mut app, id, sound);
    for _ in 0..60 {
        app.tick(FRAME);
    }
    assert_eq!(state(&app, id), None);
}

fn buses() -> AudioSettings {
    toml::from_str("[buses]\nmusic = {}\neffects = {}").unwrap()
}

fn set_bus(bus: &str, volume: f32) -> AudioCommand {
    AudioCommand::SetBus(SetBusArgs {
        bus: BusName::new(bus).unwrap(),
        volume: Some(Volume::new(volume).unwrap()),
        muted: None,
        seconds: FadeSeconds::ZERO,
    })
}

#[test]
fn an_unknown_bus_names_the_buses_of_phi_toml_and_the_nearest_one() {
    let (mut app, _) = app(buses());
    let error = apply_audio_command(&mut app.world, set_bus("musik", 0.5)).unwrap_err();
    assert_eq!(
        error.to_string(),
        "phi.toml has no audio bus musik. It has effects, music. Did you mean music? \
         Phi reads phi.toml at start, so restart the game after you add a bus."
    );
}

fn play_on(app: &mut App, id: SoundId, sound: Handle<Sound>, bus: Option<&str>) {
    apply_audio_command(
        &mut app.world,
        AudioCommand::Play(PlaySoundArgs {
            id,
            sound,
            bus: bus.map(|name| BusName::new(name).unwrap()),
            volume: Volume::new(1.0).unwrap(),
            looped: true,
            fade_in: FadeSeconds::ZERO,
        }),
    )
    .unwrap();
}

fn output_volume(app: &App, id: SoundId) -> Option<f32> {
    app.world
        .get_resource::<AudioMixer>()
        .unwrap()
        .output_volume(id)
}

fn command(app: &mut App, command: AudioCommand) {
    apply_audio_command(&mut app.world, command).unwrap();
}

#[test]
fn a_play_is_in_the_mixer_at_once() {
    let (mut app, sound) = app(buses());
    let id = SoundId::new(1);
    play_on(&mut app, id, sound, Some("music"));
    assert_eq!(state(&app, id), Some(SoundState::Waiting));
}

#[test]
fn a_play_on_an_unknown_bus_gives_an_error_and_no_sound() {
    let (mut app, sound) = app(buses());
    let id = SoundId::new(1);
    let error = apply_audio_command(
        &mut app.world,
        AudioCommand::Play(PlaySoundArgs {
            id,
            sound,
            bus: Some(BusName::new("musik").unwrap()),
            volume: Volume::new(1.0).unwrap(),
            looped: true,
            fade_in: FadeSeconds::ZERO,
        }),
    )
    .unwrap_err();
    assert!(matches!(error, AudioError::UnknownBus { .. }));
    assert_eq!(state(&app, id), None);
}

#[test]
fn a_stop_with_a_fade_stops_the_sound_at_once() {
    let (mut app, sound) = app(buses());
    let id = SoundId::new(1);
    play_on(&mut app, id, sound, None);
    app.tick(FRAME);
    command(
        &mut app,
        AudioCommand::Stop {
            id,
            fade: FadeSeconds::new(1.0).unwrap(),
        },
    );
    assert_eq!(state(&app, id), Some(SoundState::Stopping));
}

#[test]
fn a_sound_volume_and_the_master_volume_change_the_output_at_once() {
    let (mut app, sound) = app(buses());
    let id = SoundId::new(1);
    play_on(&mut app, id, sound, None);
    app.tick(FRAME);
    command(
        &mut app,
        AudioCommand::SetSoundVolume {
            id,
            volume: Volume::new(0.5).unwrap(),
            seconds: FadeSeconds::ZERO,
        },
    );
    assert_eq!(output_volume(&app, id), Some(0.5));
    command(
        &mut app,
        AudioCommand::SetVolume {
            volume: Volume::new(0.5).unwrap(),
        },
    );
    assert_eq!(output_volume(&app, id), Some(0.25));
}

#[test]
fn a_bus_volume_and_a_mute_change_the_output_at_once() {
    let (mut app, sound) = app(buses());
    let id = SoundId::new(1);
    play_on(&mut app, id, sound, Some("music"));
    command(&mut app, set_bus("music", 0.5));
    assert_eq!(output_volume(&app, id), Some(0.5));
    command(
        &mut app,
        AudioCommand::SetBus(SetBusArgs {
            bus: BusName::new("music").unwrap(),
            volume: None,
            muted: Some(true),
            seconds: FadeSeconds::ZERO,
        }),
    );
    assert_eq!(output_volume(&app, id), Some(0.0));
}

#[test]
fn a_bus_stop_stops_only_the_sounds_of_that_bus() {
    let (mut app, sound) = app(buses());
    let music = SoundId::new(1);
    let effect = SoundId::new(2);
    play_on(&mut app, music, sound, Some("music"));
    play_on(&mut app, effect, sound, Some("effects"));
    app.tick(FRAME);
    command(
        &mut app,
        AudioCommand::StopBus {
            bus: BusName::new("music").unwrap(),
            fade: FadeSeconds::ZERO,
        },
    );
    assert_eq!(state(&app, music), None);
    assert_eq!(state(&app, effect), Some(SoundState::Playing));
}

#[test]
fn a_bus_stop_of_an_unknown_bus_gives_an_error() {
    let (mut app, _) = app(buses());
    let error = apply_audio_command(
        &mut app.world,
        AudioCommand::StopBus {
            bus: BusName::new("musik").unwrap(),
            fade: FadeSeconds::ZERO,
        },
    )
    .unwrap_err();
    assert!(matches!(error, AudioError::UnknownBus { .. }));
}

#[test]
fn a_volume_change_after_a_stop_and_a_stop_of_an_ended_sound_do_nothing() {
    let (mut app, sound) = app(buses());
    let id = SoundId::new(1);
    let quiet = AudioCommand::SetSoundVolume {
        id,
        volume: Volume::new(0.2).unwrap(),
        seconds: FadeSeconds::ZERO,
    };
    play_on(&mut app, id, sound, None);
    app.tick(FRAME);
    command(
        &mut app,
        AudioCommand::Stop {
            id,
            fade: FadeSeconds::new(1.0).unwrap(),
        },
    );
    command(&mut app, quiet.clone());
    assert_eq!(output_volume(&app, id), Some(1.0));
    let stop = AudioCommand::Stop {
        id,
        fade: FadeSeconds::ZERO,
    };
    command(&mut app, stop.clone());
    command(&mut app, stop);
    command(&mut app, quiet);
    assert_eq!(state(&app, id), None);
}

#[test]
fn a_stop_and_a_volume_change_of_a_one_shot_that_ended_do_nothing() {
    let (mut app, sound) = app(buses());
    let id = SoundId::new(1);
    play(&mut app, id, sound);
    for _ in 0..60 {
        app.tick(FRAME);
    }
    assert_eq!(state(&app, id), None);
    command(
        &mut app,
        AudioCommand::SetSoundVolume {
            id,
            volume: Volume::new(0.2).unwrap(),
            seconds: FadeSeconds::ZERO,
        },
    );
    command(
        &mut app,
        AudioCommand::Stop {
            id,
            fade: FadeSeconds::new(1.0).unwrap(),
        },
    );
    assert_eq!(state(&app, id), None);
}
