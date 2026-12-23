use std::collections::BTreeMap;
use std::path::Path;

use phi_engine::{LoadedProject, ProjectError};
use phi_script::ScriptSource;
use serde_json::json;

fn load(settings: &str) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        &format!("[project]\nname = 'Buses'\n{settings}"),
        BTreeMap::from([("scenes/main.scn".to_owned(), "{}".to_owned())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
}

#[test]
fn a_project_names_two_buses_with_their_start_volumes() {
    let project = load("[audio.buses]\nmusic = { volume = 0.8 }\neffects = {}\n").unwrap();
    let manifest = serde_json::to_value(&project.manifest).unwrap();
    let buses = &manifest["audio"]["buses"];
    assert_eq!(
        buses.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["effects", "music"]
    );
    let volume = |bus: &str| buses[bus]["volume"].as_f64().unwrap() as f32;
    assert_eq!((volume("music"), volume("effects")), (0.8, 1.0));
}

#[test]
fn a_project_with_no_audio_table_has_no_buses() {
    let manifest = serde_json::to_value(&load("").unwrap().manifest).unwrap();
    assert_eq!(manifest["audio"], json!({ "buses": {} }));
}

fn assert_load_error(settings: &str, expected: &str) {
    let error = load(settings)
        .expect_err("invalid audio settings")
        .to_string();
    assert!(error.contains("phi.toml"), "no file in {error}");
    assert!(error.contains(expected), "{expected:?} missing in {error}");
}

#[test]
fn a_bus_name_has_1_to_32_letters_digits_underscores_or_hyphens_and_starts_with_a_letter() {
    let rule = "needs 1 to 32 letters, digits, _ or -, starting with a letter, such as music.";
    for name in ["Music Bus", "1music", "", "music.loud", &"a".repeat(33)] {
        assert_load_error(
            &format!("[audio.buses]\n\"{name}\" = {{}}\n"),
            &format!("[audio.buses]: \"{name}\" {rule}"),
        );
    }
    let names = ["music", "ui-clicks", "Voice_2", &"a".repeat(32)];
    let table = names.map(|name| format!("{name} = {{}}\n")).concat();
    let settings = load(&format!("[audio.buses]\n{table}")).unwrap().manifest;
    assert_eq!(
        serde_json::to_value(settings).unwrap()["audio"]["buses"]
            .as_object()
            .unwrap()
            .len(),
        4
    );
}

#[test]
fn a_project_has_32_buses_or_fewer() {
    let buses = |count: usize| {
        let table = (0..count)
            .map(|index| format!("bus{index} = {{}}\n"))
            .collect::<String>();
        format!("[audio.buses]\n{table}")
    };
    load(&buses(32)).unwrap();
    assert_load_error(&buses(40), "[audio.buses] has 40 buses. Phi allows 32.");
}

#[test]
fn a_start_volume_is_finite_and_0_or_more() {
    for (volume, got) in [("-1", "-1"), ("nan", "NaN"), ("inf", "inf")] {
        assert_load_error(
            &format!("[audio.buses]\nmusic = {{ volume = {volume} }}\n"),
            &format!(
                "[audio.buses] music: volume needs a finite value of 0 or more, such as 0.8. It got {got}."
            ),
        );
    }
    let settings =
        load("[audio.buses]\nmusic = { volume = 0 }\nloud = { volume = 2.5 }\n").unwrap();
    let buses = &serde_json::to_value(settings.manifest).unwrap()["audio"]["buses"];
    assert_eq!(
        (&buses["music"]["volume"], &buses["loud"]["volume"]),
        (&json!(0.0), &json!(2.5))
    );
}

#[test]
fn a_bus_takes_only_a_volume() {
    assert_load_error(
        "[audio.buses]\nmusic = { muted = true }\n",
        "phi.toml line 4: audio.buses.music: unknown name \"muted\". It has volume.",
    );
    assert_load_error(
        "[audio]\nbusses = {}\n",
        "phi.toml line 4: audio: unknown name \"busses\". It has buses. Did you mean buses?",
    );
}

#[test]
fn a_bad_bus_name_comes_before_a_bad_volume_of_that_bus() {
    assert_load_error(
        "[audio.buses]\n\"Music Bus\" = { volume = -1 }\n",
        "[audio.buses]: \"Music Bus\" needs",
    );
}

#[test]
fn a_bus_is_a_table() {
    assert_load_error(
        "[audio.buses]\nmusic = 0.8\n",
        "expected a bus table such as { volume = 0.8 }",
    );
}

#[test]
fn the_buses_of_a_project_start_the_mixer_at_their_volumes() {
    let project = load("[audio.buses]\nmusic = { volume = 0.8 }\n").unwrap();
    let app = project.build_app(true).unwrap();
    let mixer = app.world.get_resource::<phi_audio::AudioMixer>().unwrap();
    let music = phi_audio::BusName::new("music").unwrap();
    assert_eq!(mixer.bus_volume(&music), Some(0.8));
}
