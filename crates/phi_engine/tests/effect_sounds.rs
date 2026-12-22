//! The example games preload their effect sounds, so that the first play of each effect starts
//! at once and logs no warning.

use std::path::{Path, PathBuf};

use phi_core::App;
use phi_engine::asset::{step_frames_after_held_loads, AssetServer};
use phi_engine::audio::{
    apply_audio_command, AudioCommand, AudioMixer, BusName, FadeSeconds, PlaySoundArgs, Sound,
    SoundId, SoundIds, SoundState, Volume,
};
use phi_engine::LoadedProject;

const FRAME: f32 = 1.0 / 60.0;

fn example_dir(example: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(example)
}

/// Each WAV file in `assets/sounds` of the example is an effect sound.
fn effect_sounds(example: &str) -> Vec<String> {
    let mut sounds: Vec<String> = std::fs::read_dir(example_dir(example).join("assets/sounds"))
        .expect("the example has a sounds folder")
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".wav"))
        .map(|name| format!("assets/sounds/{name}"))
        .collect();
    sounds.sort();
    assert!(!sounds.is_empty(), "{example} has no effect sounds");
    sounds
}

fn start_after_loads(example: &str, scene: &str) -> App {
    let mut project = LoadedProject::load(example_dir(example)).expect("the project loads");
    project.manifest.project.entry_scene = scene.to_owned();
    let mut app = project.build_app(true).expect("the scene loads");
    app.startup();
    // The scripts ask for the loads in their first frame, so the second frame waits for them.
    step_frames_after_held_loads(&mut app, 2, FRAME).unwrap();
    app
}

/// A one-shot that waits for its file in the frame of its play logs a warning, so each effect
/// must play in the frame of its first play.
fn effects_that_wait(app: &mut App, sounds: &[String]) -> Vec<(String, Option<SoundState>)> {
    let plays: Vec<(String, SoundId)> = sounds
        .iter()
        .map(|path| {
            let sound = app
                .world
                .get_resource_mut::<AssetServer>()
                .unwrap()
                .load::<Sound>(path)
                .unwrap();
            let id = app
                .world
                .resource_or_default::<SoundIds>()
                .allocate()
                .unwrap();
            let play = PlaySoundArgs {
                id,
                sound,
                bus: Some(BusName::new("effects").unwrap()),
                volume: Volume::new(1.0).unwrap(),
                looped: false,
                fade_in: FadeSeconds::ZERO,
            };
            apply_audio_command(&mut app.world, AudioCommand::Play(play)).unwrap();
            (path.clone(), id)
        })
        .collect();
    app.tick(FRAME);
    let mixer = app.world.get_resource::<AudioMixer>().unwrap();
    plays
        .into_iter()
        .map(|(path, id)| (path, mixer.sound_state(id)))
        .filter(|(_, state)| *state != Some(SoundState::Playing))
        .collect()
}

#[test]
fn lampwarden_starts_the_first_play_of_each_effect_sound_at_once() {
    let mut app = start_after_loads("lampwarden", "scenes/main.scn");
    let sounds = effect_sounds("lampwarden");
    assert_eq!(effects_that_wait(&mut app, &sounds), []);
}

#[test]
fn neon_survivors_starts_the_first_play_of_each_effect_sound_at_once() {
    let mut app = start_after_loads("neon_survivors", "scenes/main.scn");
    let sounds = effect_sounds("neon_survivors");
    assert_eq!(effects_that_wait(&mut app, &sounds), []);
}
